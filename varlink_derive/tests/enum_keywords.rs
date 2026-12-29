// Regression for #157, reduced from varlinkctl introspect io.systemd.Unit.
varlink_derive::varlink!(
    unit,
    r#"
interface io.systemd.Unit
type PrivateUsers(no, self, identity, full, managed)
"#
);

#[test]
fn self_variant_preserves_wire_name() {
    use unit::PrivateUsers;

    let json = serde_json::to_string(&PrivateUsers::self_).unwrap();
    assert_eq!(json, r#""self""#);
    assert_eq!(
        serde_json::from_str::<PrivateUsers>(&json).unwrap(),
        PrivateUsers::self_
    );
}
