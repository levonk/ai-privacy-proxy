# Product Requirements Document (PRD)

## Introduction / Overview
- **Feature name:** Privacy Orchestrator Service
- **Summary:** A Rust-based privacy proxy service that provides intelligent PII (Personally Identifiable Information) detection and transformation using OpenAI's privacy-filter model. The service acts as a proxy in the AI analytics pipeline, detecting PII in requests and applying configurable transformation rules before data reaches downstream services.
- **Context:**
  - This service addresses the need for privacy protection, regulatory compliance, and safe analytics on sensitive data in AI workflows.
  - It integrates into the existing AI Dashboard pipeline: AI Dashboard Proxy 1 → Privacy Orchestrator → Headroom → OmniRoute → AI Dashboard Proxy 2 → Iron-Proxy → NordVPN → Internet
  - Related to the AI Dashboard analytics pipeline project at `/Users/micro/p/gh/levonk/infrahub/shared/active/03-container/services/ai-dashboard/`

## Goals
- Provide flexible PII transformation to support compliance with different privacy regulations (GDPR, CCPA, HIPAA, etc.)
- Enable analytics on sensitive data while preserving user privacy through intelligent redaction and substitution
- Protect user privacy by removing or transforming PII before data leaves the system
- Support configurable per-PII-type transformation rules for different use cases
- Integrate seamlessly into existing AI analytics pipeline with minimal latency impact

## User Stories

### System Administrator
- As a system administrator, I want to configure different transformation modes for different PII types so that I can comply with specific regulatory requirements.
- As a system administrator, I want to set confidence thresholds for PII detection so that I can balance false positives vs. missed PII.
- As a system administrator, I want to define context rules so that historical dates and public locations are not transformed.
- As a system administrator, I want to monitor PII detection metrics so that I can understand privacy protection effectiveness.

### Developer
- As a developer, I want to integrate the Privacy Orchestrator as a standard HTTP proxy so that I can easily add it to existing pipelines.
- As a developer, I want clear API documentation so that I can understand how to configure and use the service.
- As a developer, I want the service to be containerized so that I can deploy it consistently across environments.

### Compliance Officer
- As a compliance officer, I want to audit PII transformation rules so that I can verify regulatory compliance.
- As a compliance officer, I want to see PII detection statistics so that I can measure privacy protection effectiveness.

### Multi-Tenant Administrator
- As a multi-tenant administrator, I want to manage multiple companies/departments with separate configurations so that each tenant can have custom privacy rules.
- As a multi-tenant administrator, I want to track usage by tenant and user so that I can allocate costs and monitor compliance per organization.
- As a multi-tenant administrator, I want to ensure tenant isolation so that data and configurations are securely separated.

## Functional Requirements

### Core PII Detection
- MUST integrate with OpenAI's privacy-filter model via HuggingFace
- MUST use Candle (HuggingFace's Rust library) for model inference
- MUST support detection of 22+ PII categories including:
  - Person names (first, last, full)
  - Email addresses
  - Phone numbers
  - Social Security Numbers (SSN)
  - Physical addresses
  - Dates (birthdays, events, etc.)
  - Geographic locations
  - Health information
  - API keys and credentials
  - Credit card numbers
  - Financial information
- MUST provide confidence scores for each detected PII entity
- MUST return byte-level offsets for precise text manipulation
- MUST support English language detection in MVP

### PII Transformation Modes
MUST support the following transformation modes:

1. **Leave Alone**: No transformation applied
2. **Hash Substitution**: Replace PII with hash-based placeholder (e.g., `PRIVACY_PERSON_NAME_a7f3b...`)
3. **Redaction - Same Length**: Replace with asterisks of same length (e.g., `John Doe` → `**** ****`)
4. **Redaction - Fixed Length**: Replace with fixed-length asterisks (e.g., `John Doe` → `**********`)
5. **Masking - First/Last Characters**: Show first and last character with asterisks (e.g., `John Doe` → `J**n D**e`)
6. **Date Perturbation**: Preserve year accuracy but randomize month and day (e.g., `2024-06-22` → `2024-03-15`)
7. **Custom Pattern**: User-defined regex replacement patterns

### Per-PII-Type Configuration
MUST support configurable transformation rules per PII type:
- **Person Names**: Hash substitution (default), configurable to other modes
- **Email Addresses**: Redaction (same length), configurable
- **Phone Numbers**: Fixed length redaction, configurable
- **SSN**: Fixed length redaction (11 characters: `***-**-****`), high confidence threshold
- **Addresses**: Leave alone (default), configurable
- **Health Information**: Leave alone (default), configurable
- **Dates**: Date perturbation (preserve year), configurable
- **Locations**: Leave alone (default), configurable
- **API Keys**: Leave alone (defer to Iron-Proxy), configurable
- **Credit Cards**: Fixed length redaction, high confidence threshold

### Context Awareness
MUST support rule-based context analysis:
- **Historical Date Detection**: Ignore dates before configurable year threshold (default: 1900)
- **Public Location Detection**: Ignore known public places (configurable list)
- **Confidence Threshold Filtering**: Only transform PII above configurable confidence threshold (default: 0.7)
- **User Direct Reference**: Apply different rules for user's own data vs. third-party data (rule-based patterns)

MUST support ML-based semantic analysis (future enhancement):
- **Historical vs Personal Context**: Distinguish between historical references and personal PII
- **Business vs Personal Context**: Different transformation rules based on semantic context
- **Relational Context**: Detect if PII refers to user, client, or third party

### Configuration Management
MUST support configuration via YAML/JSON file:
- Per-PII-type transformation mode settings
- Confidence thresholds per PII type
- Context rules and exceptions
- Custom pattern definitions
- Model selection and parameters

MUST support hot-reload of configuration without service restart

### HTTP Proxy Interface
MUST provide HTTP proxy interface:
- Accept HTTP requests with text content
- Intercept request/response bodies
- Apply PII transformations based on configuration
- Forward transformed requests to upstream services
- Return transformed responses to downstream services
- Support standard HTTP methods (GET, POST, PUT, DELETE, PATCH)
- Support streaming responses

MUST provide health check endpoint: `GET /health`

MUST provide metrics endpoint: `GET /metrics`

### Exception Handling
MUST support custom exception patterns:
- Regex-based patterns to exclude from transformation
- Per-PII-type exception lists
- Global exception patterns

### Multi-Tenancy (Future Enhancement)
MUST support multi-tenant architecture:
- **Tenant Isolation**: Separate configurations and data per company/department
- **User Management**: Track users within each tenant with role-based access
- **Per-Tenant Configuration**: Custom PII transformation rules per organization
- **Usage Tracking**: Monitor and report usage metrics per tenant and user
- **Authentication**: Tenant-aware authentication and authorization
- **Data Segregation**: Complete data isolation between tenants
- **Billing Integration**: Usage-based billing per tenant (future)
- **Audit Trail**: Tenant-specific audit logs for compliance

## Non-Functional Requirements

### Performance
- PII detection latency: Target <10ms for typical requests (not critical for MVP)
- End-to-end transformation latency: Target <100ms for typical requests (not critical for MVP)
- Throughput: Support 100+ concurrent requests
- Memory usage: <2GB for typical workloads

### Security
- MUST run as non-root user in container
- MUST support TLS/HTTPS for secure communication
- MUST not log raw PII data (only metadata and metrics)
- MUST support secure configuration file handling
- MUST validate all configuration inputs
- MUST implement tenant isolation in multi-tenant mode
- MUST support authentication and authorization for multi-tenant access
- MUST ensure data segregation between tenants

### Reliability
- MUST handle model loading failures gracefully
- MUST provide fallback behavior on detection errors
- MUST log all transformation decisions for audit trail
- MUST support graceful degradation on high load

### Usability
- Configuration file MUST be well-documented with examples
- Error messages MUST be clear and actionable
- MUST provide comprehensive API documentation
- MUST include example configurations for common use cases

### Compatibility
- MUST be containerized (Docker)
- MUST support Linux x86_64 architecture
- MUST integrate with existing Docker Compose pipeline
- MUST follow existing service naming and networking conventions

## Technical Considerations

### Technology Stack
- **Language**: Rust
- **ML Framework**: Candle (HuggingFace's Rust library)
- **Model**: OpenAI privacy-filter from HuggingFace (`openai/privacy-filter`)
- **Web Framework**: Actix-web or Axum (to be decided)
- **Configuration**: YAML/JSON
- **Containerization**: Docker
- **Future UI**: Next.js (out of scope for MVP)

### Architecture
```
Privacy Orchestrator Service
├── Core Service (Rust)
│   ├── Candle Model Integration
│   ├── PII Detection Engine
│   ├── Transformation Engine
│   ├── Configuration Manager
│   ├── HTTP Proxy Interface
│   └── Metrics & Logging
└── Configuration
    ├── PII Type Rules
    ├── Transformation Modes
    ├── Context Rules
    └── Exception Patterns
```

### Data Flow
1. HTTP request received
2. Request body extracted
3. PII detection via Candle model
4. Context analysis (rule-based)
5. Apply transformation rules based on configuration
6. Transform request/response body
7. Forward to upstream service
8. Return transformed response
9. Log metrics and audit trail

### Integration Points
- **Upstream**: AI Dashboard Proxy 1
- **Downstream**: Headroom (context compression)
- **Configuration**: YAML/JSON file
- **Metrics**: AI Dashboard analytics (future integration)
- **Logging**: Structured JSON logs

### Constraints
- Model file size: ~500MB (privacy-filter model)
- Memory requirements: ~1-2GB for model loading
- CPU requirements: Modern CPU with vector instructions
- No GPU required for MVP (CPU inference sufficient)

## Success Metrics

### Technical Metrics
- PII detection accuracy: >95% on test dataset
- False positive rate: <5%
- False negative rate: <5%
- Service uptime: >99%
- Configuration reload time: <1 second

### Operational Metrics
- Average transformation latency: <100ms
- P95 transformation latency: <500ms
- Error rate: <1%
- Configuration validation success rate: 100%

### Adoption Metrics
- Number of PII types configured in production
- Number of transformation rules active
- Volume of requests processed per day
- Volume of PII entities detected per day
- Number of active tenants (multi-tenant mode)
- Number of active users per tenant (multi-tenant mode)

## Open Questions

1. **Model Selection**: Should we use the base `openai/privacy-filter` model or the multilingual variant `OpenMed/privacy-filter-multilingual`? (MVP uses English-only base model)
2. **Web Framework**: Should we use Actix-web or Axum for the HTTP interface?
3. **Configuration Format**: Should we use YAML or JSON for configuration files?
4. **Context Analysis Priority**: Should ML-based context analysis be included in MVP or deferred to Phase 2?
5. **Performance Requirements**: What are the actual latency requirements for the production pipeline?
6. **Model Storage**: Should the model be bundled with the container or loaded from external storage?
7. **Confidence Thresholds**: What are the default confidence thresholds for different PII types?
8. **Multi-Tenancy Priority**: Should multi-tenancy be included in MVP or deferred to Phase 3? (Currently deferred to future enhancement)
9. **Authentication Method**: What authentication system should be used for multi-tenant access? (OAuth2, API keys, JWT?)

## Dependencies

### External Dependencies
- HuggingFace model repository (`openai/privacy-filter`)
- Candle Rust library (HuggingFace)
- Rust toolchain and cargo
- Docker for containerization

### Internal Dependencies
- AI Dashboard Proxy 1 (upstream service)
- Headroom service (downstream service)
- Existing Docker Compose infrastructure
- Shared networking configuration (proxy-chain-network)

### Team Dependencies
- DevOps team for deployment and infrastructure
- Security team for compliance review
- Data team for PII detection validation

## Timeline / Milestones

### Phase 1: Foundation (MVP) - 4 weeks
- Week 1: Project setup, Candle integration, basic PII detection
- Week 2: Transformation engine implementation (basic modes)
- Week 3: Configuration management and HTTP proxy interface
- Week 4: Testing, documentation, and basic deployment

### Phase 2: Advanced Features - 3 weeks
- Week 1: Advanced transformation modes (date perturbation, custom patterns)
- Week 2: Context awareness (rule-based + confidence thresholds)
- Week 3: Exception handling and configuration validation

### Phase 3: Management UI - 4 weeks
- Week 1: Next.js project setup and basic UI framework
- Week 2: Configuration forms and validation
- Week 3: Real-time preview and testing interface
- Week 4: Analytics dashboard and deployment

### Phase 4: Integration and Optimization - 2 weeks
- Week 1: Pipeline integration and testing
- Week 2: Performance optimization and monitoring

### Phase 5: Multi-Tenancy (Future Enhancement) - 6 weeks
- Week 1: Multi-tenant architecture design
- Week 2: Tenant isolation and data segregation
- Week 3: Authentication and authorization system
- Week 4: Per-tenant configuration management
- Week 5: Usage tracking and billing integration
- Week 6: Multi-tenant UI and testing

### Milestones
- **M1**: MVP release (Phase 1 complete)
- **M2**: Advanced features release (Phase 2 complete)
- **M3**: Management UI release (Phase 3 complete)
- **M4**: Production deployment (Phase 4 complete)
- **M5**: Multi-tenancy release (Phase 5 complete - future)

## Out of Scope for MVP

### Explicitly Out of Scope
- Next.js management UI (deferred to Phase 3)
- Multi-language support (deferred to future phases)
- ML-based semantic context analysis (deferred to Phase 2)
- Real-time transformation preview in UI (deferred to Phase 3)
- Advanced analytics and reporting dashboard (deferred to Phase 3)
- GPU acceleration (CPU-only for MVP)
- Custom model training or fine-tuning
- Integration with external compliance systems
- Advanced exception pattern management (basic patterns only in MVP)
- Multi-tenancy support (deferred to Phase 5 - future enhancement)

### Future Enhancements
- Multi-language support using `OpenMed/privacy-filter-multilingual`
- ML-based semantic analysis for context awareness
- GPU acceleration for improved performance
- Advanced analytics dashboard
- Real-time configuration preview
- Integration with compliance management systems
- Custom model fine-tuning for specific use cases
- Multi-tenancy with tenant isolation and per-tenant configuration
- User management with role-based access control
- Usage-based billing and cost allocation
- Tenant-specific audit trails and compliance reporting

---
*Generated from PRD template*
