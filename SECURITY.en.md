# 🔐 Security policy

![aurorasauce illustration: aurora-colored pot with geometric shapes](assets/aurorasauce-docs.jpg)

[English](SECURITY.en.md) | [日本語](SECURITY.md)

- Secrets are injected from environment variables or a secret manager.
- Never commit `.env` files, private keys, operational databases, or
  bot tokens.
- Validate user input at every display, storage, and execution
  boundary.
- Error responses and logs must not contain credentials, personal
  data, or internal stack traces.
- Audit dependencies for known vulnerabilities regularly.

If you find a vulnerability, do not post the details in a public
issue; contact the repository maintainer privately instead.
