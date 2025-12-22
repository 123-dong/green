// use crate::state::ArcState;
// use axum::Json;
// use axum::response::IntoResponse;
// use lib::errors::ServiceError;
// use lib::jwt_util::AppClaims;
// use lib::proto::post::v1::ListReq;

// pub async fn h_feed(
//     State(s): State<ArcState>,
//     Extension(c): Extension<AppClaims>,
// ) -> Result<impl IntoResponse, ServiceError> {
//     info!("[debug] list post from {}", c.email);
//     let req = lib::proto::post::v1::ListReq { user_id: c.id };

//     let res = s
//         .post_grpc
//         .clone()
//         .list(req)
//         .await
//         .map_err(|e| {
//             tracing::error!("post_grpc.list error: {e}");
//             ServiceError::Unknown
//         })?
//         .into_inner();

//     Ok(Json(post))
// }
