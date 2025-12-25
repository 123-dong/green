pub mod db;
pub mod errors;
pub mod jwt_util;
pub mod util;

pub mod proto {
    pub const DESCRIPTOR: &[u8] = include_bytes!("../grpc/descriptor.bin");

    pub mod user {
        pub mod v1 {
            include!("../grpc/user.v1.rs");
        }
    }
    pub mod post {
        pub mod v1 {
            include!("../grpc/post.v1.rs");
        }
    }
}
