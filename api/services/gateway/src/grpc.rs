use lib::errors::InfraError;
use lib::proto::post::v1::{IdReq, PostRes, post_client::PostClient};
use lib::proto::user::v1::{IdsReq, UserRes, user_client::UserClient};
use std::time::Duration;
use tonic::{Request, transport::Channel};

pub async fn create_channel(dst: &str) -> Result<Channel, InfraError> {
    let endpoint = Channel::from_shared(dst.to_owned())
        .map_err(|e| InfraError::Other(format!("invalid gRPC endpoint '{}': {}", dst, e)))?
        .tcp_keepalive(Some(Duration::from_secs(30)))
        .http2_keep_alive_interval(Duration::from_secs(60))
        .connect_lazy();
    Ok(endpoint)
}

pub struct UserGrpc {
    c: UserClient<Channel>,
}
impl UserGrpc {
    pub fn new(channel: Channel) -> Self {
        Self {
            c: UserClient::new(channel),
        }
    }

    pub async fn get_info(&self, ids: Vec<String>) -> Result<Vec<UserRes>, InfraError> {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let mut req = Request::new(IdsReq { ids });
        req.set_timeout(Duration::from_secs(2));
        let res = self.c.clone().get_bulk(req).await?.into_inner();
        Ok(res.users)
    }
}

pub struct PostGrpc {
    c: PostClient<Channel>,
}
impl PostGrpc {
    pub fn new(channel: Channel) -> Self {
        Self {
            c: PostClient::new(channel),
        }
    }

    pub async fn list_by_user_id(&self, src_id: &str) -> Result<Vec<PostRes>, InfraError> {
        let mut req = Request::new(IdReq { id: src_id.into() });
        req.set_timeout(Duration::from_secs(2));
        let res = self.c.clone().list(req).await?.into_inner();
        Ok(res.posts)
    }
}
