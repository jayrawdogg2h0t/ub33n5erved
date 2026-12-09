# ub33n5erved

Typed Serde configuration for an authorized Merino/SMB integration.

This crate currently provides TOML deserialization, serialization, and
validation only. It does not establish a tunnel or connect to a Merino or SMB
server. It defines a local schema and does not claim compatibility with
Merino's own configuration format. Use the example as a template and set the
Merino listener values from your deployment's documentation.

Credentials are represented by a username and the **name** of an environment
variable containing the password. The password itself is never part of the
TOML configuration.

## Validate the example

```sh
cargo test
```
