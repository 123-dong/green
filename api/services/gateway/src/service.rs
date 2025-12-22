// use crate::state::ArcState;
// use axum::Json;
// use axum::response::IntoResponse;
// use lib::errors::ServiceError;
// use lib::proto::post::v1::ListReq;

// pub async fn s_feed(s: ArcState) -> Result<impl IntoResponse, ServiceError> {
//     let req = ListReq { user_id: "".into() };
//     let post = s
//         .post_grpc
//         .clone()
//         .list(req)
//         .await
//         .map_err(|e| ServiceError::BadRequest(format!("{e}")))?
//         .into_inner();

//     Ok(Json(post))
// }
