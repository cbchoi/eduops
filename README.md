# EduOps

EduOps는 Git 기반 버전관리와 Notion-style 문서 작업 흐름을 결합한 **Windows/Linux 데스크톱 EduTech 플랫폼** 개발 저장소입니다. 목표는 C/C++ 프로그래밍 과제를 단순 제출물로만 다루지 않고, 과제 원본, 학생별 작업공간, 제출 스냅샷, 평가 증거, 피드백, 보고서/지식 산출물을 모두 추적 가능한 교육 운영 단위로 관리하는 것입니다.

현재 저장소는 제품 구현과 시연을 위한 **controlled local develop repo**입니다. 라이브 GitHub/backend/credential 액션, 원격 저장소 변경, 배포, 릴리스, installer publication, 공식 채점/제출 수락 주장은 명시적 인간 승인 없이는 수행하지 않습니다.

## 프로젝트 소개

EduOps는 다음 문제를 해결하려는 데스크톱 우선 교육 운영 플랫폼입니다.

- 교수자는 과제 원본과 버전을 재사용하고, 학생별 제출 상태와 평가 증거를 추적해야 합니다.
- 학생은 Git CLI를 몰라도 과제 확인, 문서형 작업, C/C++ 코드 작성, 검증, 제출, 피드백 확인을 수행할 수 있어야 합니다.
- TA/운영자는 제출 이력, 자동 평가 결과, 수동 리뷰, 피드백 배포, 감사 기록을 한 흐름에서 확인해야 합니다.
- 제출물은 Git commit/SHA, assignment version, workspace snapshot, evaluation evidence, export manifest와 연결되어 재현 가능해야 합니다.
- 문서형 과제와 보고서는 Markdown/Notion-style block, 표, 코드, 그래프, 이미지, 결정/실험/회고 블록, DOCX/HWP/HWPX export 경로까지 포함해야 합니다.

현재 MVP 방향은 **fixture-local desktop MVP**입니다. 즉, 실제 학생 데이터나 라이브 GitHub를 사용하지 않고, 커밋된 fixture와 local evidence만으로 Notion-style assignment/report workspace, 편집 preview, no-live-action boundary, 검증 명령을 보여주는 데 집중합니다.

## 프로젝트 배경

기존 수업 운영 도구는 보통 다음 기능이 분리되어 있습니다.

- LMS/강의 플랫폼: 공지, 과제 배포, 성적 관리 중심
- GitHub Classroom: 저장소 생성과 제출/버전관리 중심
- Google Classroom류 도구: 수업 관리와 배포 편의성 중심
- 로컬 문서/보고서 도구: 보고서 작성과 제출 양식 중심
- 자동 채점 도구: 컴파일/테스트 결과 중심

EduOps는 이들을 무분별하게 통합하는 대신, 현재 baseline에서 **LMS 연동을 제외**하고 **GitHub-first + local-first + document-first** 방향을 선택합니다. 핵심 차별점은 다음과 같습니다.

1. 과제 원본과 학생 작업공간을 Git으로 추적한다.
2. 학생은 Git을 직접 다루지 않고 데스크톱 UI로 작업한다.
3. 과제 수행 과정은 Notion-style 문서/블록 구조로 남긴다.
4. 자동 C/C++ 평가는 advisory evidence로 시작하고, official runner는 별도 승인 후 확장한다.
5. DOCX/HWP/HWPX export는 canonical evidence를 대체하지 않는 파생 산출물로 관리한다.
6. live/backend/credential/remote mutation은 fixture gate 이후 별도 승인으로만 진행한다.

관련 근거 문서는 다음을 기준으로 합니다.

- 제품 SRS: [`docs/01-requirements/requirements-record.md`](docs/01-requirements/requirements-record.md)
- 테스트 설명: [`docs/03-verification-validation/software-test-description.md`](docs/03-verification-validation/software-test-description.md)
- 시연 시나리오: [`docs/03-verification-validation/demonstration-usage-scenarios.md`](docs/03-verification-validation/demonstration-usage-scenarios.md)
- 구현 마일스톤: [`docs/06-implementation/implementation-milestones.md`](docs/06-implementation/implementation-milestones.md)
- MVP 시연 체크리스트: [`docs/06-implementation/demo-mvp-presenter-checklist.md`](docs/06-implementation/demo-mvp-presenter-checklist.md)

## 현재 상태와 MVP 방향

현재 저장소의 즉시 시연 목표는 다음입니다.

1. 커밋된 fixture에서 Notion-style assignment/report workspace를 렌더링한다.
2. 화면에 fake/local evidence와 no-live-action boundary를 표시한다.
3. roster, assignment/submission, advisory runner, export, GitHub/mock, server-backed submission evidence path를 local fixture 또는 controlled template으로 검증한다.
4. live network, credentials, GitHub mutation, production student data 없이 reviewable local evidence를 생성한다.

현재는 production system이 아니며 다음을 주장하지 않습니다.

- live server-backed submission 완료
- SB-6 acceptance
- DEMO-1 final acceptance
- release/installer readiness
- credential handling readiness
- live GitHub/backend integration readiness

## 가정사항

### 제품 baseline 가정

- 제품은 Windows/Linux 데스크톱 애플리케이션으로 시작한다.
- Standalone web/mobile delivery는 현재 baseline에서 제외한다.
- Next.js/web UI 기술은 데스크톱 또는 platform-specific UI 안에 통제된 방식으로 패키징될 때만 허용한다.
- GitHub가 첫 repository backend이며, self-hosted Git은 이후 확장 profile이다.
- LMS integration은 현재 baseline에서 제외한다. roster/grade/audit 정보는 controlled local import/export로 처리한다.
- C/C++는 첫 평가 profile이지만, 제품 전체 범위를 C/C++ 과제에만 한정하지 않는다.
- assignment original은 학생에게 read-only이고, 학생의 수정은 student workspace 안에서만 허용한다.
- instructor assignment update는 assignment area만 갱신하고 student workspace를 덮어쓰지 않는다.
- UI는 Git 복잡성을 숨기되, 교수자/관리자가 Git evidence를 추적할 수 있어야 한다.

### 구현/운영 가정

- 모든 behavior change는 가능한 한 RED/GREEN/TDD evidence와 함께 진행한다.
- 구현은 fake/local fixture gate를 먼저 통과한 뒤 live connector로 확장한다.
- raw credential은 설정, UI payload, log, export, diagnostic, Git file에 남기지 않는다.
- protected operation은 UI 숨김만으로 막지 않고 backend/application authorization으로도 막는다.
- generated preview HTML은 local candidate evidence이며, 그 자체로 live desktop launch evidence가 아니다.
- human-observed screenshot/attestation이 없으면 desktop gate closure를 주장하지 않는다.

## 주요 사용자와 역할

| 역할 | 주요 필요 |
|---|---|
| Instructor/Professor | 과제 원본 재사용, 버전관리, 학생 관리, 제출/평가/피드백 검토, export/audit 관리 |
| Teaching Assistant | 제출 이력 확인, compile/test 실패 triage, rubric feedback 작성, 리뷰 지원 |
| Student | 과제 보기, workspace 편집, validation, submission, update notice, feedback 확인 |
| Course Operator/Admin | course/section/roster/GitHub identity/workspace/evidence/export 설정과 감사 |
| Evaluation Runner | 통제된 C/C++ compile/test/static-analysis profile 실행 및 evidence 기록 |

## 기능 요구사항 요약

아래는 SRS의 `EDUOPS-FR-*` 요구사항을 README 수준으로 요약한 것입니다. 상세 요구사항과 acceptance seed는 [`requirements-record.md`](docs/01-requirements/requirements-record.md)를 기준으로 합니다.

### 1. Course와 student management

- course, term, section, instructor, TA, due policy, repository context를 정의한다.
- roster CSV/JSON을 import/versioning하고 file hash, schema version, rejected row evidence를 남긴다.
- student record는 roster ID, section, display name, contact identifier, GitHub identity, status, privacy flag와 연결된다.
- GitHub identity claim/approval, duplicate detection, override evidence를 지원한다.
- student lifecycle은 Imported, Invited, Bound, Provisioned, Active, Submitted, Evaluated, Feedback Released, Locked/Withdrawn, Archived 상태를 가진다.
- instructor/TA dashboard는 progress, submission state, evaluation state, feedback release state를 보여준다.

### 2. Assignment와 workspace management

- Problem Bank와 Assignment Instance를 통해 reusable C/C++ assignment original을 버전관리한다.
- 학생별 isolated Student Workspace를 생성한다.
- assignment original 수정은 차단하고, student-owned workspace/knowledge 영역만 수정 가능하게 한다.
- save, revision, checkpoint, submission event를 Git commit/evidence와 연결한다.
- submission snapshot은 assignment version, student workspace state, submission branch/namespace, confirmation state를 포함한다.
- assignment update는 student work를 덮어쓰지 않고 notice/acknowledgement evidence를 남긴다.

### 3. Evaluation, review, feedback, audit

- C/C++ compile/run/unit-test/static-analysis rule 기반 automated evaluation을 지원한다.
- evaluation evidence는 input snapshot SHA, toolchain profile, command, result, log, resource limit을 포함한다.
- TA/instructor review는 제출 파일, Git history, evaluation result, rubric feedback, final grading note를 연결한다.
- feedback release는 reviewer, rubric version, timestamp, visible result set, affected student IDs를 evidence로 남긴다.
- roster import, identity binding, publication, synchronization, submission, evaluation, feedback, override, export는 audit trail을 가진다.

### 4. Repository backend와 operating mode

- GitHub-first repository backend를 전제로 하되, fake/local, mock-http, clone-readonly 등 mode gate를 둔다.
- 현재 baseline의 GitHub adapter는 clone-source 중심이며, repository creation/push/branch protection/webhook 같은 mutation은 제외한다.
- instructor, admin, student, TA, evaluator, sync, audit, offline, recovery mode별 허용/차단 action을 정의한다.
- publish, submit, release feedback, grade export, manual override 같은 high-impact transition은 명시적 confirmation과 audit evidence를 요구한다.
- offline queued work는 remote confirmed submission으로 표시하지 않는다.

### 5. Notion-style document/editor/export

- assignment instruction과 student submission은 canonical editor JSON, deterministic Markdown projection, manifest, asset evidence로 관리한다.
- Notion-style blocks는 planning, explanation, code excerpt, table, graph, image, checklist, decision, experiment, reflection, reference, report-placeholder를 포함한다.
- editor는 autosave, checkpoint, undo/redo, local history, Git-backed recovery를 지원해야 한다.
- validation은 required blocks, citations, assets, report sections, deadline, privacy/redaction, export readiness를 확인한다.
- DOCX/HWP/HWPX export는 canonical evidence를 대체하지 않는 derived output이며, source SHA, template version, tool profile, content hash, warning, redaction profile을 manifest로 남긴다.

### 6. Configuration, credential, traceability

- app-default, system, user, course, repository, runtime override scope의 configuration contract를 둔다.
- workspace root resolution과 zero-config first-run boot를 deterministic하게 처리한다.
- raw credential이 아니라 credential reference만 product boundary를 통과한다.
- RTM은 모든 SRS FR/NFR을 design/interface/test anchor와 연결한다.
- implementation task는 requirement ID, design anchor, exact test/fixture command, expected RED failure, GREEN evidence, regression/refactor command를 남긴다.

## 비기능적 요구사항 요약

아래는 SRS의 `EDUOPS-NFR-*` 요구사항을 README 수준으로 요약한 것입니다.

### 1. Desktop-first와 사용성

- Windows/Linux desktop application으로 동작해야 한다.
- 학생의 정상 작업은 Git CLI 지식 없이 수행 가능해야 한다.
- 교수자/관리자는 Git SHA, branch, submission evidence를 UI에서 추적할 수 있어야 한다.
- long-running Git/validation/evaluation/export 작업은 UI thread를 막지 않고 progress/error reporting을 제공해야 한다.

### 2. Privacy, security, authorization

- student PII, GitHub credential, grade data를 기본적으로 보호한다.
- raw token/secret은 config, log, export, diagnostic, Git artifact에 노출되지 않아야 한다.
- role separation은 UI와 backend/application permission logic 모두에서 강제되어야 한다.
- authorization decision은 actor, role, scope, resource, action, decision, reason, timestamp, audit event와 연결되어야 한다.
- C/C++ evaluation은 학생/교수 개인 파일에 접근하지 못하도록 sandbox/resource limit을 가진다.

### 3. Local-first와 evidence traceability

- disconnected/local-first drafting과 workspace edit를 지원하고, GitHub reachable 상태에서 controlled synchronization을 수행한다.
- canonical Git/Markdown/editor-JSON evidence가 source of truth이며, DOCX/HWP/HWPX/PDF export는 derived output이다.
- assignment, submission, evaluation, feedback, export, audit evidence는 재현과 분쟁 해결을 위해 추적 가능해야 한다.
- grouped requirement는 exact fixture/test command로 좁히기 전까지 coding-ready로 간주하지 않는다.

### 4. Performance, rendering, accessibility

- editor/autosave/Git checkpoint/dashboard/export/evaluation에 대해 seed performance budget을 측정한다.
- graph/table/image rendering은 deterministic review와 fallback/error evidence를 제공한다.
- Korean/English mixed editing, Korean IME composition, Unicode normalization, font fallback, search/hash stability를 검증한다.
- keyboard navigation, focus visibility, screen-reader label, non-color-only status indicator를 core workflow에서 지원한다.

## 테스트 케이스 요약

상세 테스트 정의는 [`software-test-description.md`](docs/03-verification-validation/software-test-description.md)를 기준으로 합니다. README에서는 구현자가 빠르게 파악할 수 있도록 test group을 요약합니다.

| 테스트 그룹 | 대표 테스트 ID | 목적 |
|---|---|---|
| Course/student management | `STD-001..005` | roster import, invalid row rejection, GitHub identity claim/approval, workspace provisioning |
| Assignment/workspace/sync | `STD-006..010` | assignment version publish, student assignment open/edit, update notice, workspace preservation |
| Submission/evidence | `STD-011..013`, `STD-024` | submission snapshot, offline queued vs confirmed state, audit/evidence export |
| Evaluation | `STD-014..016` | C/C++ pass/fail, compile failure, infinite loop/resource-limit evidence |
| Review/feedback | `STD-017..018` | TA review, instructor feedback release evidence |
| Role/access control | `STD-019..020`, `STD-026..028` | student/instructor blocked controls, direct-call bypass denial, authorization audit |
| Rendering | `STD-007`, `STD-021..023` | graph/table/image rendering, fallback, missing image warning |
| Knowledge/export | `STD-034..038` | Notion-style blocks, `knowledge/**`, DOCX/HWP/HWPX export, redaction/manifest |
| Editor | `STD-039..044` | controlled block editor, autosave/recovery, validation, permission, Korean IME, round-trip |
| Storage | `STD-056..067` | canonical JSON/Markdown, journal replay, index rebuild, projection determinism, migration, asset privacy |
| Demo | `STD-075..077` | DEMO-1 local fixture run, evidence package, claim boundary |
| Configuration | `STD-078..083` | config merge, secret leak scan, migration, invalid config, offline isolation, protected-config denial |
| Traceability/TDD | `STD-084..085` | RTM completeness, RED/GREEN/TDD evidence record |
| GitHub adapter | `STD-086..091` | fake-local/mock-http/clone-readonly gate, privacy naming, no-raw-secret, non-clone mutation denial |

## 현재 실행 가능한 검증 명령

저장소 루트에서 다음 명령을 실행합니다.

```bash
npm run demo:mvp
npm run m0:check
```

`npm run demo:mvp`는 발표자용 MVP readiness command입니다. Notion-style preview test, editable preview test, desktop dry-run smoke evidence, fixture-local preview generation을 묶어서 실행합니다.

직접 local preview HTML을 생성하려면 다음을 사용합니다.

```bash
node apps/desktop-ui/scripts/render-notion-style-demo-scenario.mjs --run-id local-mvp --editable
```

생성된 preview는 fixture-local HTML입니다. 로컬 검토에는 안전하지만, 그 자체로 live Tauri launch 또는 desktop gate closure evidence는 아닙니다.

## Desktop launch boundary

설정된 desktop command는 다음입니다.

```bash
npm run desktop:prepare
npm run desktop:smoke
npm run desktop:dev
npm run desktop:build
```

`desktop:dev`와 `desktop:build`는 guarded preflight command입니다. Tauri CLI와 host prerequisite을 확인하고, 실제 launch/build가 가능한 경우 사용자가 직접 실행할 명령을 안내합니다. 실제 desktop launch evidence와 final desktop gate closure는 human-observed capture/attestation이 필요합니다.

## 주요 문서 링크

- Documentation package index: [`docs/README.md`](docs/README.md)
- Controlled document index: [`docs/INDEX.md`](docs/INDEX.md)
- Requirements record: [`docs/01-requirements/requirements-record.md`](docs/01-requirements/requirements-record.md)
- Requirements traceability matrix: [`docs/01-requirements/requirements-traceability-matrix.md`](docs/01-requirements/requirements-traceability-matrix.md)
- Software test description: [`docs/03-verification-validation/software-test-description.md`](docs/03-verification-validation/software-test-description.md)
- Demonstration usage scenarios: [`docs/03-verification-validation/demonstration-usage-scenarios.md`](docs/03-verification-validation/demonstration-usage-scenarios.md)
- Implementation milestones: [`docs/06-implementation/implementation-milestones.md`](docs/06-implementation/implementation-milestones.md)
- Demo scenario MVP plan: [`docs/06-implementation/notion-style-demo-scenario-mvp-plan.md`](docs/06-implementation/notion-style-demo-scenario-mvp-plan.md)
- Demo MVP presenter checklist: [`docs/06-implementation/demo-mvp-presenter-checklist.md`](docs/06-implementation/demo-mvp-presenter-checklist.md)
- Native WebView screenshot checkpoint: [`docs/06-implementation/native-webview-notion-style-evidence-checkpoint.md`](docs/06-implementation/native-webview-notion-style-evidence-checkpoint.md)
- Desktop app development plan: [`docs/06-implementation/desktop-app-development-plan.md`](docs/06-implementation/desktop-app-development-plan.md)
- Server-backed submission roadmap: [`docs/06-implementation/server-backed-submission-roadmap.md`](docs/06-implementation/server-backed-submission-roadmap.md)
- SB-5 evidence validation template: [`docs/06-implementation/server-backed-submission-live-canary-evidence-validation-template.md`](docs/06-implementation/server-backed-submission-live-canary-evidence-validation-template.md)

## 개발 원칙

- 작은 Ralph/RLOO checkpoint 단위로 진행한다.
- behavior change는 RED/GREEN test와 focused validation을 우선한다.
- repository validation 후 `ralph.md`에 resume/evidence를 남긴다.
- local-safe change만 commit한다.
- 명시적 인간 승인 없이 push, publish, deploy, live service call, credential read, remote mutation을 수행하지 않는다.
