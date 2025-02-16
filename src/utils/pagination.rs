use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct PaginationParams {
    pub page: Option<u32>,
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub total: u64,
    pub page: u32,
    pub limit: u32,
    pub total_pages: u32,
}

impl PaginationParams {
    pub fn get_limit(&self) -> u32 {
        self.limit.unwrap_or(10).min(100)
    }

    pub fn get_offset(&self) -> u32 {
        let page = self.page.unwrap_or(1).max(1);
        (page - 1) * self.get_limit()
    }
}

pub fn paginate<T>(data: Vec<T>, total: u64, params: &PaginationParams) -> PaginatedResponse<T> {
    let limit = params.get_limit();
    let page = params.page.unwrap_or(1);
    let total_pages = ((total as f64) / (limit as f64)).ceil() as u32;

    PaginatedResponse {
        data,
        total,
        page,
        limit,
        total_pages,
    }
}
