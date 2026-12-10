# KARBAFT & GROUND
## Master Context, Architecture Direction & Engineering Handover

**Date:** December 10, 2026  
**Planning horizon:** 2026–2036  
**Current phase:** Practical SDK design and incremental product development  
**Status:** Consolidated working context — not a finalized architecture specification

---

# 1. Purpose of This Document

This document consolidates the results of an extended architectural exploration conducted between the founder, ChatGPT, and Claude.

The original Claude browser session was lost. This document restores the relevant working context so that development can continue without repeating the entire research process.

The conceptual exploration has progressed sufficiently.

We now want to focus on:

- The actual codebase.
- Practical SDK design.
- Engineering quality.
- Commercially useful capabilities.
- Customer feedback.
- Measurable outcomes.
- Incremental architectural improvement.

Do not restart the philosophical or broad architectural exploration unless a concrete engineering problem requires it.

---

# 2. Founder and Operating Model

Karbaft is being developed by a technically experienced solo founder working with AI coding agents.

The founder has experience in:

- Software engineering.
- Full-stack development.
- Systems architecture.
- Linux infrastructure.
- Geomatics and engineering.
- Business software development.

The intended operating model is a small, highly leveraged software company in which one human, supported by AI, can develop, operate, maintain, market, sell, and continuously improve software serving many independent businesses.

This is an engineering and commercial objective, not a claim that complete automation is currently achievable.

Human time, attention, money, and operational capacity are limited resources.

Architecture must respect these limitations.

---

# 3. Product Vision

Karbaft is an AI-native business platform designed to help small and medium-sized businesses establish, operate, manage, understand, automate, and grow their businesses.

It is not intended to be merely:

- A website builder.
- A CRM.
- An ERP.
- A chatbot.
- An automation platform.
- An AI content generator.

These are capabilities that may form part of a broader integrated business environment.

The long-term objective is to help businesses:

1. Understand themselves.
2. Understand their environment.
3. Establish a digital presence.
4. Attract customers.
5. Communicate effectively.
6. Convert opportunities into business.
7. Manage operations.
8. Deliver products and services.
9. Measure performance.
10. Identify opportunities and risks.
11. Automate repetitive activities.
12. Learn and adapt.

AI should be a native participant in these activities, operating within explicitly delegated authority.

Humans remain responsible for consequential decisions.

---

# 4. Ground and Karbaft

Maintain a clear conceptual distinction between Ground and Karbaft.

## Ground

Ground is the reusable software engineering foundation and business application runtime.

Its responsibilities potentially include:

- Application composition.
- Data persistence.
- Identity and authority.
- Command execution.
- Business capabilities.
- Module and plugin contracts.
- User interfaces.
- Intelligence integration.
- Configuration.
- Observability.
- Testing.
- Application lifecycle.

Ground should remain useful beyond the Karbaft commercial service.

## Karbaft

Karbaft is the commercial product and business operator.

Its responsibilities include:

- Customer acquisition.
- Sales.
- Industry-specific offerings.
- Customer onboarding.
- Hosting.
- Deployment.
- Billing.
- AI and communication services.
- Customer support.
- Product development.
- Maintenance and upgrades.

Karbaft should use Ground for its own business operations wherever practical.

Do not distort the general platform solely to accommodate the internal requirements of a software company.

---

# 5. Geographic Scope

Our long-term research and architectural scope includes 19 countries.

## Domestic market

- Iran.

## Persian Gulf

- United Arab Emirates.
- Saudi Arabia.
- Oman.
- Qatar.
- Kuwait.
- Bahrain.

## West Asia

- Iraq.
- Turkey.
- Jordan.

## Caucasus

- Azerbaijan.
- Armenia.
- Georgia.

## Central Asia

- Kazakhstan.
- Uzbekistan.
- Turkmenistan.
- Tajikistan.

## South Asia

- Afghanistan.
- Pakistan.

This is a long-term design and research scope.

It is not a commitment to enter all markets simultaneously.

Our principle is:

**Think globally, start locally.**

The first commercial focus is dental clinics in Shiraz and Fars Province, Iran.

Expansion should be driven by customer demand, commercial evidence, operational capacity, and legal feasibility.

---

# 6. Target Businesses

The platform should eventually accommodate a broad range of small and medium-sized businesses.

Candidate sectors include:

- Dental and healthcare clinics.
- Retail and wholesale.
- Restaurants and food services.
- Engineering and construction.
- Architecture and surveying offices.
- Education and training.
- Repair and technical services.
- Tourism and hospitality.
- Small manufacturing.
- Real estate and brokerage.
- Personal and professional services.
- Logistics and transportation.
- Agriculture.
- Digital products and services.

Do not assume every industry requires a separate application architecture.

Investigate common capabilities while preserving legitimate domain-specific behavior.

---

# 7. Business Classification

Industry classification alone is insufficient.

Businesses can also be classified by their operational characteristics.

Candidate value-delivery patterns include:

- Goods trading.
- Manufacturing and transformation.
- Appointment-based services.
- Project-based services.
- Brokerage and matching.
- Subscription and membership.
- Asset rental.
- Composite services.
- Transportation and logistics.
- Seasonal production.

Additional dimensions include:

## Settlement

- Immediate payment.
- Prepayment.
- Credit.
- Installments.
- Deferred payment.
- Subscription.
- Third-party payment.
- Insurance.

## Customer acquisition

- Physical location.
- Referrals.
- Search engines.
- Social media.
- Content marketing.
- Direct sales.
- Marketplaces.
- Tenders.

These are working hypotheses, not a validated universal business ontology.

Avoid premature abstraction.

---

# 8. Business Capability Landscape

Potentially reusable business capabilities include:

## Market and growth

- Website and digital presence.
- Market research.
- Lead generation.
- CRM.
- Marketing.
- Content creation.
- Campaigns.
- Customer communication.
- Reviews and reputation.
- Sales analytics.

## Commerce

- Product and service catalog.
- Pricing.
- Quotations.
- Orders.
- Contracts.
- Invoicing.
- Payments.
- Subscriptions.

## Operations

- Appointments.
- Scheduling.
- Projects.
- Tasks.
- Workflows.
- Service delivery.
- Production.
- Inventory.
- Procurement.

## Resources

- People.
- Assets.
- Equipment.
- Materials.
- Capacity.
- Time.
- Financial resources.

## Management

- Reporting.
- Analytics.
- Documents.
- Knowledge.
- Goals.
- Policies.
- Financial management.

## Intelligence

- AI assistance.
- Information gathering.
- Research.
- Analysis.
- Planning.
- Automation.
- Content generation.
- Dynamic responses.
- Environmental monitoring.
- Decision support.

This is a capability landscape, not a requirement to implement every capability or create a separate module for each item.

---

# 9. Agreed Technology Stack

Our selected foundation is:

- Rust.
- SQLite.
- Svelte.
- TypeScript.
- Linux.
- Browser-based interfaces.
- Conversational and messaging interfaces.
- Replaceable AI providers.
- Replaceable external service providers.

Do not reopen technology selection without a concrete and compelling engineering reason.

The chosen stack should be exploited fully before introducing additional frameworks, databases, languages, or infrastructure.

SQLite is the selected initial operational database for independent business instances.

This does not prohibit other storage technologies for genuinely different future workloads.

---

# 10. Agreed Engineering Principles

The founder has explicitly agreed with the following objectives and constraints:

- Minimal CPU and RAM consumption.
- Minimal external dependencies.
- Simplicity of development and maintenance.
- Independent deployment of each business.
- Composition and reuse of components.
- Compatibility with future AI generations.
- Ability to operate the company with one human supported by AI.
- Very low operational cost.
- Gradual entry into industries and countries.
- Revenue generation alongside development.
- AI as a native architectural participant.
- AI access to business capabilities.
- AI understanding of business goals and state.
- Conversion of repetitive activities into deterministic automation.
- Independence from a particular AI provider.
- Continuity of essential operations without AI.
- Business ownership of its information.
- Isolation of customer information.
- Limited and controllable AI authority.
- Operation history.
- Backup and recovery.
- Data portability and export.
- Multilingual and multiscript support.
- Support for different currencies and calendars.
- Replaceable payment and communication providers.
- Operation under international internet restrictions.
- Compatibility with different national regulations.

Additional founder principles:

- Think globally, start locally.
- Do not make things unnecessarily complicated.
- Balance functionality against complexity.
- Use a Core, Module, and Plugin architectural direction.
- Be practical, result-driven, and outcome-driven.
- Improve architecture through actual code, feedback, and measurements.

These objectives may conflict.

Evaluate trade-offs rather than pretending all objectives can be maximized simultaneously.

---

# 11. Architectural Direction

The current architectural direction is:

- Core.
- Modules.
- Plugins.
- Industry Packs.
- Country Packs.
- Business Configuration.

The detailed implementation boundaries remain open to engineering evidence.

## Core

Shared mechanisms and guarantees.

Candidate responsibilities:

- Identity.
- Authority.
- Persistence.
- Transactions.
- Command execution.
- History and audit.
- Events.
- Module registration.
- Configuration.
- Scheduling.
- External-effect coordination.
- Application lifecycle.

Keep the Core small and coherent.

Do not automatically promote every reusable business concept into Core.

## Modules

Business or intelligence capabilities.

Examples:

- CRM.
- Appointments.
- Website.
- Content.
- Messaging.
- Inventory.
- Projects.
- Analytics.
- Knowledge.
- Automation.

Modules should own their domain behavior and relevant data contracts.

## Plugins

Replaceable implementations and external integrations.

Examples:

- SMS providers.
- Messaging platforms.
- AI providers.
- Payment gateways.
- Storage providers.
- Information sources.
- Publishing channels.
- Tax integrations.

Plugin does not necessarily imply dynamic loading or an independent process.

## Industry Packs

Composition of capabilities for an industry.

Potential contents:

- Enabled modules.
- Default configuration.
- Templates.
- Domain knowledge.
- Terminology.
- Initial data.
- Policies.
- Default intelligent roles.

## Country Packs

Localization and country-specific requirements.

Potential contents:

- Language.
- Writing system.
- Currency.
- Calendar.
- Timezone.
- Holidays.
- Tax requirements.
- Communication providers.
- Payment providers.
- Data residency requirements.
- Relevant regulatory policies.

## Business Configuration

Individual business identity, branding, settings, goals, policies, permissions, and operational preferences.

Packs and configuration do not necessarily represent separate runtime layers.

---

# 12. Native Code Versus Declarative Systems

The initial architecture exploration considered a dynamic metamodel, declarative entities, runtime definitions, and a custom expression language.

The revised candidate moved toward:

- Native Rust modules.
- Typed business entities.
- Native SQL and existing persistence mechanisms.
- Svelte interfaces.
- Typed runtime configuration.
- Limited declarative rules where justified.

Reasons include:

- Strong compiler verification.
- Existing language ecosystems.
- AI coding agents' familiarity with mainstream languages.
- Reduced need to maintain a custom internal platform.
- Better debugging and testing.
- Lower implementation complexity.

However, runtime configuration remains important because not every business-specific adjustment should require a software release.

The working direction is a hybrid:

- Structural changes through reviewed native code.
- Business-specific variation through typed configuration.
- Repetitive operational behavior through constrained automation.
- Standard interfaces through schema-driven mechanisms.
- Specialized interfaces through native Svelte components.

Avoid creating a custom DSL, ORM, interpreter, or universal metamodel without demonstrated need.

---

# 13. Deployment and Isolation

The preferred architectural direction is independent business instances.

A candidate deployment model is:

- One business instance.
- One operating-system process.
- One SQLite database.
- Business-owned files and configuration.
- Explicit resource limits.
- Independently managed lifecycle.

Benefits may include:

- Simpler tenant isolation.
- Easier portability.
- Independent backup and restore.
- Country-specific hosting.
- Reduced cross-tenant failure propagation.
- Potential on-premises deployment.

However, separate SQLite files alone do not provide complete security isolation.

Process permissions, operating-system users, filesystem permissions, secrets, network access, and resource limits must also be considered.

The resource and operational costs of independent instances require actual measurement.

Do not introduce containers, microVMs, distributed databases, or orchestration platforms without evidence of need.

---

# 14. Three Candidate System Boundaries

The revised architectural exploration identified three potentially useful system boundaries.

## Business Runtime

Runs an individual business.

It should continue essential operations without:

- A central control plane.
- External environmental intelligence.
- An available AI model.

## Control Plane

Manages the fleet of business instances.

Candidate responsibilities:

- Provisioning.
- Deployment.
- Version management.
- Health monitoring.
- Resource monitoring.
- Billing summaries.
- Backup coordination.
- Recovery.
- Upgrade management.

The control plane should not require unrestricted access to customer databases.

## Commons

A potential shared public information and environmental intelligence capability.

Examples:

- Public economic information.
- Industry developments.
- Regulations.
- Public market information.
- Technology developments.
- Public events and calendars.

Collecting shared information once may reduce duplicated work across businesses.

Private business context, decisions, memory, and authority must remain appropriately isolated.

Commons is a promising architectural candidate, not an immediate implementation requirement.

Do not build a large Commons infrastructure before practical demand exists.

---

# 15. Business as an Open Intelligent System

We explored the analogy of a business as a living cell operating within a dynamic environment.

The business should potentially understand:

## Itself

- Identity.
- Goals.
- Capabilities.
- Resources.
- Customers.
- Suppliers.
- Relationships.
- Policies.
- Operational state.
- History.
- Performance.

## Its environment

- Markets.
- Competitors.
- Customer demand.
- Macroeconomic conditions.
- Regulations.
- Technology.
- Social media.
- Opportunities.
- Risks.

## Its interaction with the environment

- Information acquisition.
- Interpretation.
- Communication.
- Marketing.
- Content creation.
- Decision-making.
- Authorized action.
- Outcome measurement.
- Learning.

This conceptual model is sufficiently explored for now.

Do not turn it into an elaborate ontology, control-system framework, or multi-agent architecture.

Use it as product direction and implement only capabilities justified by actual needs.

---

# 16. Intelligence Architecture

AI should be a native participant rather than an isolated chatbot.

Potentially reusable intelligence mechanisms include:

- Model access.
- Context construction.
- Knowledge retrieval.
- Structured output.
- Tool discovery.
- Tool execution.
- Proposal generation.
- Information extraction.
- Content generation.
- Research.
- Analysis.
- Planning.
- Scheduling.
- Cost metering.
- Evaluation.

A lightweight intelligence runtime with configurable roles may be sufficient.

Possible roles include:

- Researcher.
- Observer.
- Analyst.
- Content creator.
- Communicator.
- Customer assistant.
- Operator.
- Evaluator.

These roles do not necessarily require separate agents, services, or processes.

## Authority

AI must not bypass business rules, authorization, validation, or audit mechanisms.

Prefer:

- Read-only access where sufficient.
- Explicitly scoped capabilities.
- Structured proposals.
- Human approval for consequential actions.
- Controlled execution for authorized routine operations.
- Clear budgets.
- Traceability.

## Deterministic automation

Repeated, predictable activities should gradually become deterministic automation where appropriate.

Do not spend model tokens repeatedly solving problems that can be handled reliably by ordinary software.

## Security

Account for:

- Prompt injection.
- Untrusted external information.
- Sensitive business data.
- Data exfiltration.
- Excessive authority.
- Incorrect model outputs.
- External provider restrictions.
- Communication consent.
- Irreversible actions.

No current prompt-injection defense should be treated as a complete security guarantee.

---

# 17. Internationalization

Design with future international use in mind, but implement incrementally.

Important concerns include:

- RTL and LTR layouts.
- Arabic, Latin, Cyrillic, and other writing systems.
- Unicode normalization.
- Language-specific search.
- Translation keys.
- Currency codes and precision.
- Timezones.
- Gregorian, Jalali, and other calendars.
- Country-specific working weeks and holidays.
- Local communication channels.
- Payment providers.
- Tax and invoicing requirements.
- Data residency.

Country-specific legal claims must be independently verified before commercial implementation.

Do not assume a country pack alone can solve legal, licensing, payment, or regulatory restrictions.

---

# 18. Feedback, Observability, and Optional Telemetry

The founder wants architecture to evolve through real usage rather than endless theoretical discussion.

Distinguish three categories.

## Local observability

Information retained within the business instance for diagnostics and operation.

Examples:

- Errors.
- Logs.
- Performance.
- Resource usage.
- Queue status.
- AI usage.
- Failed operations.
- Backup status.

## Essential operational metrics

Minimal information required to operate a hosted service.

Examples:

- Instance health.
- Version.
- Resource consumption.
- Service availability.
- Backup status.

## Optional product telemetry

Transparent, configurable, consent-based information used to improve the product.

Examples:

- Aggregated module usage.
- Operation durations.
- Feature adoption.
- Automation success.
- AI cost.
- Reliability indicators.

Private business content, customer messages, documents, and prompts must not be collected by default.

Prefer lightweight counters and existing infrastructure over a dedicated telemetry platform.

Measure commercial outcomes as well as technical metrics.

---

# 19. Current Focus: Ground SDK

The conceptual architecture exploration is now sufficiently complete.

The immediate engineering focus is the SDK.

The SDK should enable humans and AI coding agents to create, extend, compose, test, deploy, and maintain business capabilities without repeatedly understanding or modifying unrelated Core internals.

The SDK is not necessarily a separate crate, package, framework, or product.

It is the coherent public development surface of Ground.

Its purpose is to reduce the marginal cost of developing the next commercially useful capability.

---

# 20. Candidate SDK Responsibility Areas

We identified four practical development areas.

## Backend SDK

- Entities.
- Validation.
- Commands.
- Queries.
- Events.
- Permissions.
- Transactions.
- Persistence.
- Migrations.
- Jobs.
- Configuration.
- Module registration.

## Frontend SDK

- Svelte components.
- Design system.
- Design tokens.
- Layouts.
- Forms.
- Tables.
- Generated interfaces.
- Specialized views.
- Navigation.
- Localization.
- Typed API access.
- Error handling.

## Integration SDK

- Provider contracts.
- Payment providers.
- AI providers.
- Messaging providers.
- Information sources.
- Publishing channels.
- External APIs.
- Webhooks.
- Provider conformance tests.

## Development Kit

- Documentation.
- Reference implementations.
- Testkit.
- Fixtures.
- Fake providers.
- Diagnostics.
- Machine-readable manifests.
- Developer tooling.
- Compatibility checks.
- Build and deployment support.

These are responsibility categories, not a requirement for four independent packages.

Prefer the smallest coherent implementation.

---

# 21. SDK Design for Humans and AI

Both humans and AI coding agents should be first-class SDK consumers.

Important properties:

- Strong typing.
- Explicit contracts.
- Discoverability.
- Machine-readable schemas.
- Structured errors.
- Clear permission requirements.
- Minimal boilerplate.
- Reliable examples.
- Fast tests.
- Predictable module registration.
- Clear dependency boundaries.
- Useful documentation.
- Explicit extension mechanisms.

The correct and secure development path should also be the easiest path.

An AI coding agent implementing a business capability should not need to read the entire repository or reproduce authentication, authorization, persistence, audit, and external-effect mechanisms.

However, reading Core code is not automatically a failure. Legitimate architectural investigation and debugging remain necessary.

---

# 22. SDK Assessment Already Conducted

Claude previously inspected a limited subset of the repository.

Repository reported in the latest assessment:

https://github.com/mbaneshi/karbaft

Branch reported:

dev

The exact commit SHA and release version were not established in that assessment.

Files reportedly inspected:

- KERNEL.md
- docs/PRIMITIVES.md
- docs/architecture/ARCHITECTURE_BASELINE.md
- Platform design specification
- ADR 0006
- crates/core/src/module.rs
- crates/core/src/command.rs
- crates/core/src/capability/mod.rs
- crates/modules/faq/src/lib.rs
- crates/modules/leads/src/lib.rs

The assessment did not directly inspect all relevant implementation areas.

In particular, Server, Hub, Providers, Entity implementation, Svelte dashboard, tests, and deployment tooling were not fully inspected.

Treat the following findings as provisional.

---

# 23. Reported Existing SDK Foundations

Claude reported that Ground already contains:

- Module manifests.
- ModuleBuilder.
- ModuleRegistry.
- Explicit module registration.
- Typed entities.
- Schema generation.
- Generated CRUD.
- Typed commands.
- Command permission metadata.
- Command autonomy metadata.
- Commands::run execution pipeline.
- AI tool discovery.
- Provider traits.
- Fake providers.
- Provider contract tests.
- Module activation.
- Execution context.
- Event logging.
- Outbox mechanisms.

The FAQ module reportedly demonstrates a minimal entity-based module in approximately 41 lines.

The existing architecture baseline reportedly proposes a logical SDK boundary through:

ground_core::sdk

A separate SDK crate was deferred.

The key conclusion was that substantial SDK foundations already exist.

Do not rebuild them unnecessarily.

---

# 24. Reported SDK Gaps

Claude identified the following potential issues:

- Some hooks receive raw SQLite connections.
- Audit enforcement may depend on command implementations.
- Some modules access Core internals directly.
- Custom command registration exposes internal store types.
- Domain-specific errors may require Core changes.
- Module settings may be incomplete.
- Entity identifiers may lack module qualification.
- Command output schemas may be missing.
- A common Query contract may be missing.
- Jobs and scheduling may be incomplete.
- Module-level integration test support may be insufficient.
- Localization labels may be hardcoded.
- Capability registration may use a closed structure.

These findings require verification against the current repository.

Do not assume the previous assessment reflects the latest implementation.

---

# 25. Important Review Corrections

ChatGPT raised several concerns about the previous SDK assessment.

## Repository freshness

Some reported missing capabilities appeared inconsistent with earlier development reports.

Kavenegar, Zibal, Wallet, Analytics, and related functionality may already exist.

Establish the exact repository, branch, commit, and release before planning changes.

Source code is the primary evidence of implementation.

Architecture documents may describe historical decisions or intended functionality rather than current behavior.

## Architecture baseline

Existing architecture decisions are useful but not immutable.

Do not reject an alternative solely because an older document rejected it.

Evaluate actual requirements, evidence, security, performance, complexity, and commercial value.

## Frontend SDK

Schema-driven interfaces are valuable for standard CRUD and configuration.

They are not necessarily sufficient for:

- Calendars.
- Visual editors.
- Content studios.
- Analytical dashboards.
- Point-of-sale interfaces.
- AI conversations.
- Specialized workflows.

Investigate coexistence of generated interfaces and native Svelte interfaces.

Do not assume dynamic frontend plugin loading is necessary.

## SQL access

Do not treat the elimination of all raw SQL as an absolute objective.

Specialized queries, analytics, computation, and performance optimization may legitimately require SQL.

Distinguish controlled escape hatches from unauthorized architectural bypasses.

## Authorization and audit

A mandatory permission declaration is useful but does not prove that all execution paths are authorized.

Inspect actual routes, handlers, hooks, provider operations, and data access.

Where practical, enforce important guarantees structurally rather than relying on developers or AI agents to remember them.

---

# 26. Practical SDK Validation

Use real commercial capabilities to validate the SDK.

Potential reference consumers:

- Karbaft CRM.
- Lead management.
- Sales follow-up.
- Dental appointments.
- Website composition.
- Content creation.
- Publishing.
- Messaging.
- Market research.
- Analytics.
- AI assistance.
- Customer onboarding.
- Deployment.

Do not create disposable demonstration modules when commercially useful modules can provide equivalent engineering evidence.

Introduce SDK improvements alongside their real consumers.

Avoid turning SDK development into a separate large project that delays revenue.

---

# 27. Commercial Strategy

The immediate commercial focus is dental clinics in Shiraz.

The founder intends to engage customers directly, demonstrate working software, understand actual needs, and initially perform some activities manually.

Repeated activities can then be converted into reusable modules, integrations, or automation.

Potential early value propositions:

- Professional website.
- Digital presence.
- Lead capture.
- Customer communication.
- Appointment inquiries.
- Follow-up.
- Content creation.
- Marketing assistance.
- Analytics.
- Customer retention.

Entering through growth and communication capabilities may allow Karbaft to coexist with existing clinic software.

This is a commercial hypothesis requiring customer validation.

Do not assume that the first release must replace a clinic's entire management system.

Clinical records, medical decisions, and sensitive health-data processing require separate security, legal, and product decisions.

---

# 28. Engineering Success Metrics

Measure the effectiveness of the architecture and SDK through actual development and operation.

Candidate metrics:

## Development

- Time to implement a capability.
- Human intervention.
- AI coding cost.
- Verification time.
- Test execution time.
- Repeated code.
- Unnecessary Core modifications.
- Compatibility problems.

## Runtime

- CPU.
- RAM.
- Storage.
- Latency.
- Reliability.
- Startup time.
- Backup and recovery.
- Operational effort.

## Intelligence

- Model cost.
- Token consumption.
- Task success.
- Human approval requirements.
- Automation success.
- Incorrect or rejected outputs.

## Commercial

- Time to customer value.
- Time to revenue.
- Customer onboarding time.
- Customer retention.
- Revenue generated.
- Time saved.
- Actual feature adoption.

Establish baselines before setting arbitrary numerical targets.

Metrics should guide decisions, not become objectives detached from customer value.

---

# 29. What We Deliberately Avoid

Unless evidence demonstrates a real need, avoid:

- Large architectural rewrites.
- Premature microservices.
- Custom programming languages.
- Universal metamodels.
- Custom ORMs.
- Unnecessary DSLs.
- Dynamic plugin loading.
- WASM infrastructure.
- Complex multi-agent frameworks.
- Premature workflow engines.
- Separate services for every capability.
- Large telemetry platforms.
- Premature marketplaces.
- Excessive code generation.
- Excessive abstraction.
- Speculative compatibility commitments.
- Large documentation projects disconnected from implementation.
- Repeated conceptual research.
- Building features without real consumers.

These are default deferrals, not permanent prohibitions.

---

# 30. Decision Status

Distinguish the following categories in all future work.

## Agreed

- Product direction.
- Long-term geographic scope.
- Initial dental market.
- Selected technology stack.
- Engineering constraints.
- Core, Module, Plugin direction.
- AI-native capabilities.
- Independent business deployment.
- Practical, incremental, outcome-driven development.
- Feedback and optional telemetry.
- Current focus on SDK.

## Proposed

- Exact SDK boundaries.
- Four SDK responsibility areas.
- Business Runtime, Control Plane, Commons separation.
- Native code and typed configuration hybrid.
- Intelligence runtime details.
- Industry and Country Pack mechanisms.
- Transaction handles.
- Domain error contracts.
- Generated and specialized UI coexistence.

## Reported implemented

Implementation claims from previous development reports and limited repository inspection.

These must be verified against the current codebase.

## Open

- Exact public SDK surface.
- Core and module dependency enforcement.
- Transaction and audit enforcement.
- Query contracts.
- Scheduling contracts.
- Frontend composition.
- Module-owned migrations.
- Provider extension mechanisms.
- Internationalization implementation.
- SDK testkit design.
- Deployment tooling.
- AI context and authority implementation.
- Appropriate telemetry mechanisms.
- Commercial feature priorities.

---

# 31. Immediate Assignment for Claude Code

You are now working inside the actual Ground/Karbaft repository.

Continue from this document rather than restarting the architectural exploration.

## Step 1: Establish the current repository state

Identify:

- Repository.
- Current branch.
- Commit SHA.
- Release version.
- Working tree status.
- Relevant architecture documents.

Determine whether previous reports refer to the same repository and version.

Do not modify anything during this initial assessment.

## Step 2: Complete the SDK assessment

Inspect the actual implementation of:

- Core.
- Module registration.
- Entity system.
- Commands and queries.
- Authorization.
- Transactions.
- Event logging.
- Outbox.
- Provider interfaces.
- Provider implementations.
- Server routes.
- Hub.
- AI tools.
- Svelte dashboard.
- Design system.
- Shared components.
- Tests.
- Build tooling.
- Deployment.
- Observability.

Do not repeat a broad architecture audit.

Focus specifically on the engineering surface required to develop, test, compose, and maintain real capabilities.

## Step 3: Identify existing foundations

Determine:

- What already serves as SDK.
- What is working well.
- What needs clearer boundaries.
- What causes actual developer friction.
- What introduces security or correctness risks.
- What is genuinely missing.

Use repository evidence and file references.

## Step 4: Propose a minimal SDK plan

For every proposed change, identify:

1. Existing implementation.
2. Actual problem.
3. Real consumer.
4. Minimal proposed change.
5. Affected files or components.
6. Expected benefit.
7. Engineering cost.
8. Verification method.
9. Commercial relevance.

Classify each proposal as:

- Necessary now.
- Introduce with the next real consumer.
- Defer until evidence justifies it.
- Avoid.

## Step 5: Preserve working functionality

Do not propose a major rewrite without compelling evidence.

Prefer small, independently verifiable improvements.

Use existing Rust, SQLite, Svelte, and TypeScript mechanisms wherever practical.

## Step 6: Preserve project knowledge

Inspect the existing documentation structure.

Recommend where the durable conclusions of this handover should be recorded.

Avoid duplicate or contradictory documents.

Distinguish agreed decisions, proposed architecture, implementation evidence, and unresolved questions.

Do not write or commit documents until approved.

---

# 32. Expected First Response

Provide a concise, practical engineering response containing:

1. Your understanding of the current direction.
2. Exact repository state.
3. Corrections to outdated assumptions.
4. Existing SDK foundations.
5. Important SDK gaps.
6. Recommended minimal SDK boundaries.
7. Backend and frontend developer experience.
8. Real reference capabilities.
9. Prioritized implementation plan.
10. Verification and measurement strategy.
11. Decisions requiring founder approval.

Respond in Persian while preserving English technical terminology.

Do not implement changes yet.

Do not restart the ten-year conceptual discussion.

Do not produce another speculative architecture manifesto.

Stop after presenting the assessment and practical next steps.

---

# 33. Final Guiding Principle

We are building software for businesses, not an architecture for its own sake.

We develop the SDK to make commercially useful software easier to build.

We do not build products merely to demonstrate the SDK.

The architecture should evolve through this continuous cycle:

Design → Implement → Test → Deploy → Measure → Learn → Improve.

**Think globally. Start locally. Keep it simple. Build real value.**
