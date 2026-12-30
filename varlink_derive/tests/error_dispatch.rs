use varlink::{AsyncConnectionHandler, Interface};

// These interface errors share names with CallTrait helpers but have different signatures.
varlink_derive::varlink_file!(sync_api, "tests/org.example.collision.varlink");
varlink_derive::varlink_file_async!(async_api, "tests/org.example.collision.varlink");

struct Service;

impl sync_api::VarlinkInterface for Service {
    fn check(&self, _: &mut dyn sync_api::Call_Check, _: String) -> varlink::Result<()> {
        unreachable!("invalid calls must fail before dispatch")
    }
}

#[async_trait::async_trait]
impl async_api::VarlinkInterface for Service {
    async fn check(&self, _: &mut dyn async_api::Call_Check, _: String) -> varlink::Result<()> {
        unreachable!("invalid calls must fail before dispatch")
    }
}

#[tokio::test]
async fn dispatch_uses_standard_errors() {
    let sync = sync_api::new(Box::new(Service));
    let asynchronous = async_api::new(std::sync::Arc::new(Service));
    for (method, expected) in [
        (
            "org.example.collision.Check",
            "org.varlink.service.InvalidParameter",
        ),
        (
            "org.example.collision.Unknown",
            "org.varlink.service.MethodNotFound",
        ),
    ] {
        let request = varlink::Request::create(method, None);
        let mut output = Vec::new();
        sync.call(&mut varlink::Call::new(&mut output, &request))
            .unwrap();
        let reply: varlink::Reply =
            serde_json::from_slice(output.strip_suffix(&[0]).unwrap()).unwrap();
        assert_eq!(reply.error.as_deref(), Some(expected));

        let mut server = varlink::sansio::Server::new();
        server.push_request(request);
        asynchronous.handle(&mut server, None).await.unwrap();
        assert_eq!(server.poll_transmit().unwrap().payload, output);
    }
}
