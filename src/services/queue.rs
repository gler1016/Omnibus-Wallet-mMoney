use crate::{error::AppError, models::TokenTransfer};
use backoff::{Error as BackoffError, ExponentialBackoff};
use chrono::{DateTime, Utc};
use deadpool_lapin::{Manager, Pool as RMQPool};
use futures_util::StreamExt;
use lapin::{
    options::{BasicConsumeOptions, BasicPublishOptions},
    types::{AMQPValue, FieldTable},
    BasicProperties,
};
use sqlx::PgPool;
use tracing::{debug, error, info, warn};

pub struct QueueService {
    db_pool: PgPool,
    rmq_pool: RMQPool,
    batch_size: usize,
    queue_name: String,
    retry_count: u32,
}

impl QueueService {
    pub fn new(
        db_pool: PgPool,
        rmq_pool: RMQPool,
        queue_name: &str,
        batch_size: usize,
        retry_count: u32,
    ) -> Self {
        info!(
            "Initializing OmnibusService with batch_size: {}, retry_count: {}",
            batch_size, retry_count
        );

        Self {
            db_pool,
            rmq_pool,
            batch_size,
            queue_name: queue_name.to_string(),
            retry_count,
        }
    }

    pub async fn start_processing(&self) -> Result<(), AppError> {
        info!("Starting message processing for queue: {}", self.queue_name);

        let rmq_conn = self
            .rmq_pool
            .get()
            .await
            .map_err(|e| AppError::RabbitMQ(e.to_string()))?;

        let channel = rmq_conn
            .create_channel()
            .await
            .map_err(|e| AppError::Parse(e.to_string()))?;

        // Set up queues
        let retry_queue = format!("{}_retry", self.queue_name);
        let dlq = format!("{}_dlq", self.queue_name);

        // Declare queues
        for queue in &[&self.queue_name, &retry_queue, &dlq] {
            channel
                .queue_declare(
                    queue,
                    lapin::options::QueueDeclareOptions::default(),
                    FieldTable::default(),
                )
                .await
                .map_err(|e| AppError::Parse(e.to_string()))?;
        }

        let mut consumer = channel
            .basic_consume(
                &self.queue_name,
                "omnibus_consumer",
                BasicConsumeOptions::default(),
                FieldTable::default(),
            )
            .await
            .map_err(|e| AppError::Parse(e.to_string()))?;

        let mut batch = Vec::with_capacity(self.batch_size);

        info!("Starting message consumption loop");
        while let Some(delivery_result) = consumer.next().await {
            match delivery_result {
                Ok(delivery) => {
                    let retry_count = delivery
                        .properties
                        .headers()
                        .as_ref()
                        .and_then(|h| h.inner().get("retry_count"))
                        .and_then(|v| v.as_long_int())
                        .unwrap_or(0) as u32;

                    match self
                        .process_message(delivery.data.as_ref(), retry_count)
                        .await
                    {
                        Ok(_) => {
                            debug!("Successfully processed message");
                            delivery
                                .ack(lapin::options::BasicAckOptions::default())
                                .await
                                .map_err(|e| AppError::Processing {
                                    message: e.to_string(),
                                    retryable: true,
                                })?;

                            batch.push(delivery.data);
                            if batch.len() >= self.batch_size {
                                self.process_batch(&batch).await?;
                                batch.clear();
                            }
                        }
                        Err(AppError::Processing { retryable, .. })
                            if retryable && retry_count < self.retry_count =>
                        {
                            self.handle_retry(&channel, &delivery, retry_count).await?;
                        }
                        Err(e) => {
                            error!("Processing error: {}", e);
                            self.send_to_dlq(&channel, &delivery.data, &e.to_string())
                                .await
                                .map_err(|e| AppError::Processing {
                                    message: "Failed to acknowledge message.".to_string(),
                                    retryable: true,
                                })?;
                            delivery
                                .ack(lapin::options::BasicAckOptions::default())
                                .await
                                .map_err(|e| AppError::Processing {
                                    message: "Failed to acknowledge message.".to_string(),
                                    retryable: true,
                                })?;
                        }
                    }
                }
                Err(e) => error!("Error receiving message: {}", e),
            }
        }

        // Process remaining messages
        if !batch.is_empty() {
            info!("Processing remaining {} messages", batch.len());
            self.process_batch(&batch).await?;
        }

        Ok(())
    }

    async fn process_message(&self, data: &[u8], _retry_count: u32) -> Result<(), AppError> {
        let message =
            serde_json::from_slice::<TokenTransfer>(data).map_err(|e| AppError::Processing {
                message: format!("Failed to parse message: {}", e),
                retryable: false,
            })?;

        debug!(
            "Processing message: mint={}, to={}, amount={}",
            message.mint, message.to, message.amount
        );

        // message processing logic here
        Ok(())
    }

    async fn handle_retry(
        &self,
        channel: &lapin::Channel,
        delivery: &lapin::message::Delivery,
        retry_count: u32,
    ) -> Result<(), AppError> {
        warn!(
            "Retrying message. Attempt {}/{}",
            retry_count + 1,
            self.retry_count
        );

        let mut headers = FieldTable::default();
        headers.insert(
            "retry_count".into(),
            AMQPValue::LongLongInt((retry_count + 1) as i64),
        );

        let retry_queue = format!("{}_retry", self.queue_name);

        channel
            .basic_publish(
                "",
                &retry_queue,
                BasicPublishOptions::default(),
                &delivery.data,
                BasicProperties::default().with_headers(headers),
            )
            .await
            .map_err(|e| AppError::Processing {
                message: "Failed to acknowledge message.".to_string(),
                retryable: true,
            })?;

        delivery
            .ack(lapin::options::BasicAckOptions::default())
            .await
            .map_err(|e| AppError::Processing {
                message: "Failed to acknowledge message.".to_string(),
                retryable: true,
            })?;
        Ok(())
    }

    async fn send_to_dlq(
        &self,
        channel: &lapin::Channel,
        data: &[u8],
        error: &str,
    ) -> Result<(), AppError> {
        let mut headers = FieldTable::default();
        headers.insert("error".into(), AMQPValue::LongString(error.into()));

        let dlq = format!("{}_dlq", self.queue_name);

        channel
            .basic_publish(
                "",
                &dlq,
                BasicPublishOptions::default(),
                data,
                BasicProperties::default().with_headers(headers),
            )
            .await
            .map_err(|e| AppError::Processing {
                message: "Failed to acknowledge message.".to_string(),
                retryable: true,
            })?;

        error!("Message sent to DLQ with error: {}", error);
        Ok(())
    }

    async fn process_batch(&self, messages: &[Vec<u8>]) -> Result<(), AppError> {
        info!("Processing batch of {} messages", messages.len());

        let parsed_messages: Vec<TokenTransfer> = messages
            .iter()
            .filter_map(|msg| serde_json::from_slice(msg).ok())
            .collect();

        // Extract unique addresses
        let addresses: Vec<&str> = parsed_messages.iter().map(|msg| msg.to.as_str()).collect();

        debug!("Processing {} unique addresses", addresses.len());

        // Use backoff for database operations
        // let backoff = ExponentialBackoff::default();
        // backoff::future::retry(backoff, || async {
        // let transaction = client.transaction().await?;

        // Your batch processing logic here

        // transaction.commit().await.map_err(|e| {
        //     error!("Transaction failed: {}", e);
        //     BackoffError::transient(e)
        // })
        // })
        // .await?;

        println!("{:?}", addresses);
        info!("Successfully processed batch");
        Ok(())
    }
}
