pub mod db;
pub mod errors;
pub mod jwt_util;
pub mod util;

pub mod proto {
    pub const DESCRIPTOR: &[u8] = include_bytes!("../gen/desc.bin");

    pub mod user {
        pub mod v1 {
            include!("../gen/user.v1.rs");
        }
    }
    pub mod post {
        pub mod v1 {
            include!("../gen/post.v1.rs");
        }
    }
    pub mod follow {
        pub mod v1 {
            include!("../gen/follow.v1.rs");
        }
    }
}
