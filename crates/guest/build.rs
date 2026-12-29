//! The server side of Virtax's guest service contract (`virtax.init.Guest`), written out by hand so that building this
//! needs no protoc.

fn main() {
    let codec = "tonic_prost::ProstCodec";
    let guest = tonic_build::manual::Service::builder()
        .name("Guest")
        .package("virtax.init")
        .method(
            tonic_build::manual::Method::builder()
                .name("configure")
                .route_name("Configure")
                .input_type("crate::service::ConfigureRequest")
                .output_type("crate::service::ConfigureAnswer")
                .codec_path(codec)
                .build(),
        )
        .method(
            tonic_build::manual::Method::builder()
                .name("hook")
                .route_name("Hook")
                .input_type("crate::service::HookRequest")
                .output_type("crate::service::HookAnswer")
                .codec_path(codec)
                .build(),
        )
        .build();
    tonic_build::manual::Builder::new().build_client(true).build_server(true).compile(&[guest]);
}
