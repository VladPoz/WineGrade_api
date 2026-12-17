//! The JSON envelope every API response shares: `success`, `data`, and `message`.

use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Serialize;

#[derive(Serialize)]
pub struct Success<T> {
    success: bool,
    data: T,
    message: String,
    #[serde(skip)]
    status: StatusCode,
}

impl<T: Serialize> IntoResponse for Success<T> {
    fn into_response(self) -> Response {
        let status = self.status;

        (status, Json(self)).into_response()
    }
}

pub fn ok<T: Serialize>(data: T, message: impl Into<String>) -> Success<T> {
    Success {
        success: true,
        data,
        message: message.into(),
        status: StatusCode::OK,
    }
}

pub fn created<T: Serialize>(data: T, message: impl Into<String>) -> Success<T> {
    Success {
        status: StatusCode::CREATED,
        ..ok(data, message)
    }
}

#[derive(Serialize)]
pub struct Page<T> {
    success: bool,
    data: Vec<T>,
    message: String,
    current_page: u64,
    per_page: u64,
    total: u64,
    last_page: u64,
}

impl<T: Serialize> IntoResponse for Page<T> {
    fn into_response(self) -> Response {
        Json(self).into_response()
    }
}

pub fn page<T: Serialize>(paginator: Paginator<T>, message: impl Into<String>) -> Page<T> {
    Page {
        success: true,
        current_page: paginator.current_page(),
        per_page: paginator.per_page(),
        total: paginator.total(),
        last_page: paginator.last_page(),
        data: paginator.into_items(),
        message: message.into(),
    }
}
