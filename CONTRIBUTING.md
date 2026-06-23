# Contributing to Privacy Orchestrator

Thank you for your interest in contributing to Privacy Orchestrator! This document outlines the contribution process, guidelines, and the dual licensing agreement.

## Contribution Agreement

### Dual Licensing Grant

By contributing to this project, you agree to the following terms:

1. **Grant of Rights**: You grant the project maintainers (github.com/levonk) the perpetual, worldwide, non-exclusive, no-charge, royalty-free, irrevocable copyright license to reproduce, prepare derivative works of, publicly display, publicly perform, sublicense, and distribute your contributions and such derivative works.

2. **Dual Licensing**: You grant the project maintainers the right to license your contributions under both:
   - The GNU Affero General Public License version 3 (AGPL-3.0)
   - A commercial license for proprietary use

3. **Irrevocability**: This grant is irrevocable and cannot be revoked by you at any time.

4. **Warranty**: You confirm that you have the right to grant these rights and that your contribution does not violate any third-party rights.

5. **No Additional Compensation**: You understand that you will not receive any compensation for your contribution beyond the rights granted in this agreement.

### Why Dual Licensing?

This dual licensing model allows the project to:
- Remain free and open-source for the community (AGPL-3.0)
- Generate revenue to support ongoing development (commercial licenses)
- Provide enterprise users with licensing options that meet their requirements
- Ensure sustainability of the project

## Getting Started

### Prerequisites

- Rust toolchain (stable)
- Cargo package manager
- Git
- Docker (for containerization)
- Familiarity with the project architecture

### Development Setup

1. Fork the repository
2. Clone your fork: `git clone https://github.com/YOUR_USERNAME/ai-privacy-proxy.git`
3. Create a branch: `git checkout -b feature/your-feature-name`
4. Install dependencies: `cargo build`
5. Run tests: `cargo test`

## Contribution Guidelines

### Code Standards

- Follow Rust best practices and idiomatic code
- Use `cargo fmt` for formatting
- Use `cargo clippy` for linting
- Write comprehensive tests for new features
- Document public APIs with rustdoc comments

### Commit Messages

- Use clear, descriptive commit messages
- Follow conventional commit format: `type(scope): description`
- Examples:
  - `feat(detection): add support for email PII type`
  - `fix(transformation): resolve hash collision issue`
  - `docs(readme): update installation instructions`

### Pull Request Process

1. Update the relevant documentation
2. Add tests for new functionality
3. Ensure all tests pass: `cargo test`
4. Ensure code is formatted: `cargo fmt`
5. Ensure no linting warnings: `cargo clippy -- -D warnings`
6. Update the CHANGELOG if applicable
7. Submit a pull request with a clear description

### Code Review

All contributions must undergo code review before merging. Reviewers will check:
- Code quality and style
- Test coverage
- Documentation
- Security implications
- Performance impact

## Types of Contributions

### Bug Fixes

- Report bugs using GitHub Issues
- Include reproduction steps
- Provide environment details
- Submit fixes with tests

### Features

- Discuss large features in GitHub Issues first
- Follow the project architecture
- Include comprehensive tests
- Update documentation

### Documentation

- Improve existing documentation
- Add examples and tutorials
- Fix typos and errors
- Translate documentation (if applicable)

### Performance Improvements

- Benchmark before and after
- Explain the optimization approach
- Ensure no regressions

## Security

### Security Vulnerabilities

For security vulnerabilities, please contact:
- Email: security@levonk.com
- Do not open public issues for security problems

### Security Guidelines

- Never commit secrets or credentials
- Validate all user inputs
- Follow secure coding practices
- Use dependency scanning tools

## Testing

### Test Requirements

- Unit tests for all new functions
- Integration tests for new features
- Edge case coverage
- Performance tests for critical paths

### Running Tests

```bash
# Run all tests
cargo test

# Run specific test
cargo test test_name

# Run with output
cargo test -- --nocapture

# Run benchmarks
cargo bench
```

## Documentation

### Code Documentation

- Document public APIs with rustdoc
- Include examples in documentation
- Explain complex algorithms
- Document configuration options

### Project Documentation

- Keep README.md up to date
- Update architecture diagrams
- Document breaking changes
- Maintain CHANGELOG.md

## Community Guidelines

### Code of Conduct

- Be respectful and inclusive
- Provide constructive feedback
- Focus on what is best for the community
- Show empathy towards other community members

### Communication

- Use GitHub Issues for discussions
- Be patient with responses
- Provide context and details
- Accept feedback gracefully

## Recognition

Contributors will be recognized in:
- CONTRIBUTORS.md file
- Release notes
- Project documentation

## Questions?

For questions about contributing:
- Open a GitHub Issue
- Check existing documentation
- Contact maintainers at maintainers@levonk.com

## License Agreement Confirmation

By submitting a pull request or contributing code to this repository, you confirm that you have read, understood, and agree to the contribution agreement outlined above. You acknowledge that your contributions will be dual-licensed under AGPL-3.0 and commercial license, and that this grant is irrevocable.

Thank you for contributing to Privacy Orchestrator!