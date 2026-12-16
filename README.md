# nestrs-passport

Passport strategy integration for Nest Rust HTTP requests.

[Workspace and examples](../../README.md)

## Module imports

`#[Module(imports = [PassportModule])]` imports the empty base module, as in
NestJS. When an application needs to inject its configured `PassportRegistry`,
use `PassportModule::register(registry)` in the same `imports` list instead.
