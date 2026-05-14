---
title: GitHub Topology and Token Model
document_id: SWENG-EDUTECH-GITHUB-TOPOLOGY
version: 0.1.0
status: draft
date: 2026-05-13
owner: pre-develop
quality_context: ISO 9001 draft documented information
---

# GitHub Topology and Token Model

## 1. Purpose

Define the controlled GitHub topology and credential model needed for GitHub-first repository backend operation.

## 2. Topology candidates

| Candidate | Strength | Risk | Initial stance |
|---|---|---|---|
| Organization per institution/course group | Clear admin boundary and team model | Requires org ownership/permissions | Preferred production topology |
| Repository per assignment instance with submission branches | Centralized review and branch protection | Large branch count, naming privacy | Current concept baseline |
| Repository per student workspace | Strong isolation | Repository explosion and provisioning cost | Evaluate for privacy-sensitive courses |
| Self-hosted Git later | More control | Operational burden | Future extension only |

## 3. Naming and privacy rules

Branch/repository names should avoid raw student numbers where other students or external collaborators can see them. Use internal pseudonymous IDs and map them through controlled roster/identity records.

## 4. Token model

| Token type | Use | Control |
|---|---|---|
| GitHub App installation token | Preferred automation for org/repo operations | Short-lived, scoped, auditable |
| OAuth user token | User-authorized actions | Least scope; avoid background admin automation where possible |
| PAT | Development/admin fallback only | Not preferred for production; never stored raw |
| SSH deploy key | Repo-specific Git operation | Scoped per repo; rotate/revoke policy required |

Raw tokens shall not be stored in project docs, logs, exports, or student workspaces. Store references/fingerprints only.

## 5. Traceability

- Requirements: `EDUOPS-FR-023`, `EDUOPS-FR-059`
- Constraints: `EDUOPS-CON-007`, `EDUOPS-CON-010`
- Decision: `EDUOPS-DEC-032`
- Risk: `EDUOPS-R-035`
