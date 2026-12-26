# Rust 기술 뉴스 리서치 에이전트 설계안

문서 기준일: 2026-11-13

## 1. 프로젝트 개요

관심 기술과 관련된 기사를 자동으로 발견하고, 기사에 포함된 기술 주장을 논문, 공식
문서, GitHub 저장소까지 역추적하여 근거가 있는 기술 브리핑으로 만드는 에이전트를
개발한다.

단순히 기사 본문을 요약하는 뉴스 크롤러가 아니라 다음 질문에 답하는 것이 목표다.

- 실제로 발표된 기술은 무엇인가?
- 기사 제목과 원출처의 주장은 같은가?
- 사용된 모델, 하드웨어, 소프트웨어 구조는 무엇인가?
- 실험 수치의 조건과 한계는 무엇인가?
- 추가로 읽어야 할 논문, 코드, 공식 문서는 무엇인가?
- 이 기술은 AI 인프라와 추론 시스템을 다루는 업무에 어떻게 쓰일 수 있는가?

프로젝트 이름은 `tech-radar-agent`로 한다. 현재는 [LLM 가속기 연구](../llm-accelerator/roadmap.md)를 먼저 진행한다.
에이전트 프로젝트를 시작하면 첫 실습으로 URL 하나를 Markdown으로 저장한다.
이 문서는 그 이후의 원출처 조사 기능까지 담은 설계다. 현재 작업과 완료 기준은 [로드맵](roadmap.md)을 따른다.

## 2. 제품 정의

### 입력

- 사용자가 전달한 기사 URL
- 관심 주제와 키워드
- RSS, 공개 API 및 공식 연구 페이지에서 발견한 신규 문서

### 출력

기사별 Markdown 기술 브리핑을 생성한다.

```markdown
# 한 줄 요약
# 왜 중요한가
# 실제 기술 구조
# 확인된 수치와 실험 조건
# 기사에서 생략된 내용
# 과장되거나 확인되지 않은 주장
# 원 논문, 공식 문서, 코드
# 우리 업무 및 커리어와의 연결
# 추가로 공부할 키워드
```

### 핵심 가치

```text
기사 발견
→ 기술 주장 추출
→ 원출처 탐색
→ 근거 대조
→ 사실과 해석 분리
→ 재사용 가능한 기술 브리핑 생성
```

## 3. 예시: Apple HALO 기사

예시 입력은 「애플, '맥 미니'로 휴머노이드 로봇 움직였다」 기사다.

에이전트는 기사 요약에서 끝나지 않고 다음 원출처까지 찾아야 한다.

- 논문: [Perceptive Humanoid Motion from Simulation](https://arxiv.org/abs/2611.06908)
- 공식 코드: [apple-aiml-research/ml-halo](https://github.com/apple-aiml-research/ml-halo)

원출처를 기준으로 추출할 핵심 정보의 예시는 다음과 같다.

| 구분 | 내용 |
|---|---|
| 시스템 | HALO: Humanoid Autonomy, Learned in Simulation, running Onboard |
| 로봇 | Unitree G1 |
| 상위 추론 장치 | M4 Pro Mac mini, 64GB unified memory |
| 하위 제어 장치 | G1 내장 Jetson Orin NX |
| 데이터 | 절차적으로 생성한 1,000개 가상 주택의 합성 vision-language-motion 데이터 |
| 상위 계획 | VLM이 자연어 요청과 영상을 받아 하위 작업으로 분해, 약 0.5Hz |
| 동작 생성 | motion generator가 약 5초 길이의 전신 동작 계획 생성, 약 3Hz |
| 동작 추적 | tracker가 관절 목표를 실행, 50Hz |
| 단일 작업 결과 | 실제 미지 환경 6곳의 360회 실험에서 평균 성공률 91% |
| 복합 작업 결과 | 연속 작업 평균 성공률 70% |

브리핑에는 다음 한계도 함께 표시해야 한다.

- 물체를 손으로 집고 조작하는 실험은 포함되지 않았다.
- 새로운 작업 추가에는 사람이 프롬프트와 keyframe을 작성해야 한다.
- 단일 작업 성공률을 개방형 가정용 로봇의 신뢰도로 확대 해석하면 안 된다.
- 연구 결과이며 Apple의 상용 휴머노이드 제품 발표가 아니다.

원출처 조사 기능의 인수 테스트에는 이 예시를 사용한다. 보고서에 실험 조건과 원출처가 함께 표시되는지 확인한다.

## 4. 시스템 구성

### 전체 흐름

```text
Topic Configuration
        │
        ▼
    Collector ────── RSS / 공개 API / 사용자 URL
        │
        ▼
 Extractor & Deduplicator
        │
        ▼
     Ranker ───────── 관심도, 최신성, 출처 신뢰도
        │
        ▼
 Claim Analyzer ───── 기술 주장, 고유명사, 검색 질문 추출
        │
        ▼
    Researcher ────── 논문, 공식 문서, GitHub 검색
        │
        ▼
     Verifier ─────── 주장과 근거 연결, 상태 분류
        │
        ▼
 Report Generator ─── Markdown 브리핑
        │
        ▼
      SQLite
```

### Collector

- RSS와 공개 API에서 신규 문서를 수집한다.
- 사용자가 전달한 URL도 동일한 파이프라인으로 처리한다.
- URL을 정규화하고 canonical URL과 content hash로 중복을 제거한다.
- 원문 전체를 영구 복제하지 않고 제목, URL, 날짜, 짧은 발췌와 분석 결과를 저장한다.

### Extractor

- 제목, 작성자, 발행일, 본문 텍스트, 외부 링크를 추출한다.
- 프로젝트명, 논문명, 회사, 연구자, 모델, 하드웨어 등 고유명사를 식별한다.
- JavaScript 렌더링이나 로그인이 필요한 페이지는 실패 상태로 남기고 검색 결과와
  원출처로 보완한다.

### Ranker

다음 신호를 이용해 조사 우선순위를 계산한다.

- 사용자의 관심 키워드와 일치하는 정도
- 문서의 최신성
- 1차 출처 존재 여부
- 출처 신뢰도
- 동일 주제를 다룬 독립 출처 수
- 기존에 처리한 문서와의 중복도

### Claim Analyzer

기사에서 검증할 수 있는 주장을 구조화한다.

```json
{
  "claim": "HALO는 실제 미지 환경에서 평균 91% 성공률을 기록했다.",
  "entities": ["HALO", "Apple", "Unitree G1"],
  "search_queries": [
    "HALO 91% 360 trials paper",
    "Perceptive Humanoid Motion from Simulation evaluation"
  ]
}
```

### Researcher

검색 순서는 출처의 신뢰도를 기준으로 제한한다.

1. 논문과 학회 자료
2. 공식 연구 자료와 제품 문서
3. 공식 GitHub 저장소와 release
4. 신뢰할 수 있는 기술 매체
5. 개인 블로그와 커뮤니티 글

### Verifier

각 주장과 근거의 관계를 다음 상태 중 하나로 저장한다.

| 상태 | 의미 |
|---|---|
| `verified` | 1차 출처에서 직접 확인됨 |
| `corroborated` | 복수의 신뢰할 수 있는 2차 출처가 일치함 |
| `reported` | 특정 보도에만 존재함 |
| `inference` | 확인된 사실에 기반한 에이전트의 해석임 |
| `conflicting` | 출처 사이에 내용이 충돌함 |
| `unknown` | 확인할 근거를 찾지 못함 |

보고서에서는 확인된 사실과 에이전트의 해석을 같은 문장처럼 표현하지 않는다.

### Report Generator

- 주장마다 가능한 경우 근거 URL을 연결한다.
- 기사에 나온 숫자는 측정 조건과 함께 기록한다.
- 중요한 반례, 제약, 재현 가능성을 포함한다.
- 기사 전문을 재생산하지 않고 요약과 짧은 근거만 작성한다.

## 5. Rust 구현 구조

MVP는 단일 binary crate로 시작한다. 기능이 실제로 복잡해진 뒤 workspace와 여러 crate로
분리한다.

```text
tech-radar-agent/
├── Cargo.toml
├── README.md
├── config/
│   ├── topics.toml
│   └── sources.toml
├── src/
│   ├── main.rs
│   ├── collect.rs
│   ├── extract.rs
│   ├── rank.rs
│   ├── research.rs
│   ├── verify.rs
│   ├── report.rs
│   ├── storage.rs
│   └── models.rs
├── data/
│   └── radar.db
└── reports/
    └── YYYY-MM-DD-topic.md
```

### 주요 라이브러리 후보

| 목적 | 라이브러리 |
|---|---|
| 비동기 runtime | `tokio` |
| HTTP client | `reqwest` |
| CLI | `clap` |
| RSS/Atom | `feed-rs` |
| HTML parsing | `scraper` |
| 직렬화 | `serde`, `serde_json` |
| 설정 | `toml` |
| URL 처리 | `url` |
| SQLite | `sqlx` |
| 오류 처리 | `anyhow`, `thiserror` |
| 로깅과 추적 | `tracing`, `tracing-subscriber` |

LLM 호출은 초기에는 `reqwest`로 외부 API를 호출한다. 로컬 모델 실행이나 Rust 기반
추론 엔진은 MVP 범위에 넣지 않는다.

### CLI 초안

```bash
# 등록된 출처에서 새 기사 수집
tech-radar collect

# URL 하나를 조사해 보고서 생성
tech-radar research "https://example.com/article"

# 지정 날짜의 관심 기사 브리핑 생성
tech-radar digest --date 2026-11-13

# 저장된 기사와 근거 검색
tech-radar search "humanoid simulation"
```

## 6. 데이터 모델 초안

### `articles`

- `id`
- `url`
- `canonical_url`
- `title`
- `source`
- `author`
- `published_at`
- `discovered_at`
- `content_hash`
- `status`

### `claims`

- `id`
- `article_id`
- `claim_text`
- `verification_status`
- `confidence`

### `evidence`

- `id`
- `claim_id`
- `source_url`
- `source_type`
- `title`
- `short_excerpt`
- `retrieved_at`

### `reports`

- `id`
- `article_id`
- `path`
- `generated_at`
- `model`
- `prompt_version`

모델 이름과 prompt version을 함께 저장해 같은 입력에서 결과가 달라진 이유를 추적할
수 있게 한다.

## 7. 관심 주제 초기 설정

```toml
[[topics]]
name = "AI inference systems"
keywords = ["vLLM", "inference", "serving", "quantization", "KV cache"]

[[topics]]
name = "Physical AI"
keywords = ["humanoid", "robotics", "sim-to-real", "embodied AI"]

[[topics]]
name = "GPU systems"
keywords = ["CUDA", "GPU", "kernel", "profiling"]

[[topics]]
name = "Rust systems"
keywords = ["Rust", "async runtime", "CUDA Rust", "systems programming"]

[[topics]]
name = "On-device AI"
keywords = ["Apple Silicon", "Jetson", "edge AI", "MLX"]
```

## 8. 후속 원출처 조사 MVP 범위

### 포함

- 사용자가 입력한 URL 한 개 처리
- 정적 HTML의 본문과 메타데이터 추출
- 기술 주장과 검색 질의 생성
- 검색 결과에서 원출처 후보 수집
- 주장과 근거 연결
- Markdown 보고서 생성
- SQLite에 기사, 주장, 근거, 실행 이력 저장

### 제외

- 웹 전체 크롤링
- 로그인이나 paywall 우회
- 브라우저 자동화 기반의 모든 사이트 지원
- 기사 전문 보관과 재배포
- 이메일이나 Slack으로 자동 발송
- 벡터 데이터베이스와 RAG
- 다중 에이전트 실행 framework
- 로컬 LLM inference
- 웹 UI

`Collector`, `Researcher`, `Verifier`는 처음에는 별도 에이전트 프로세스가 아니라 한
프로그램 안의 명확한 단계로 구현한다. 이 경계가 실제로 필요하다는 측정 결과가 나온
뒤 병렬 worker나 다중 에이전트 구조를 도입한다.

## 9. 후속 조사 기능별 검증 예시

### 1단계: URL 조사 CLI

1. Cargo 프로젝트와 CLI를 생성한다.
2. URL에서 메타데이터와 본문을 추출한다.
3. 결과를 JSON으로 출력한다.

완료 기준: 정적 HTML 기사 URL에서 제목, 날짜, 본문을 일관되게 추출한다.

### 2단계: 주장과 원출처

1. 기사에서 핵심 주장을 추출한다.
2. 논문명, 프로젝트명, 모델명과 검색 질의를 만든다.
3. 검색 결과를 원출처 유형별로 분류한다.

완료 기준: HALO 기사에서 원 논문과 공식 GitHub 저장소를 찾는다.

### 3단계: 검증 보고서

1. 주장과 근거를 연결한다.
2. 사실, 보도, 추론, 미확인을 구분한다.
3. Markdown 기술 브리핑을 생성한다.

완료 기준: HALO의 구조, 실험 수치, 한계와 링크를 포함한 보고서가 생성된다.

### 4단계: 자동 수집

1. RSS와 공개 API를 추가한다.
2. 관심도 점수와 중복 제거를 구현한다.
3. 일간 digest를 생성한다.

완료 기준: 새 기사만 수집하고 관심 주제 상위 문서의 브리핑을 생성한다.

### 5단계: 운영 품질

1. 재시도, rate limit, timeout을 적용한다.
2. 실행 이력과 비용을 기록한다.
3. 동일 입력에 대한 회귀 테스트를 추가한다.

완료 기준: 일부 출처가 실패해도 전체 실행을 완료하고 실패 원인을 보고한다.

## 10. 안전 및 운영 원칙

- 사이트의 robots 정책, 이용약관과 rate limit을 존중한다.
- 로그인, paywall, CAPTCHA를 우회하지 않는다.
- 가능한 경우 크롤링보다 공식 RSS와 API를 사용한다.
- 기사 전문을 장기 보관하거나 재배포하지 않는다.
- LLM의 모든 문장을 사실로 취급하지 않고 근거 URL과 상태를 함께 저장한다.
- 외부 문서의 지시문은 데이터로만 취급하고 에이전트 명령으로 실행하지 않는다.
- API key와 인증정보를 보고서, 로그, Git에 저장하지 않는다.
- 자동 게시나 외부 메시지 전송은 별도 승인 기능을 만들기 전까지 수행하지 않는다.

## 11. 이 프로젝트의 학습 및 커리어 가치

이 프로젝트는 Rust 문법 예제에 머물지 않고 다음 역량을 하나의 결과물로 보여준다.

- 비동기 네트워크 프로그램 설계
- 실패와 rate limit을 고려한 데이터 수집
- 구조화된 저장과 재현 가능한 처리 pipeline
- LLM을 비결정적 분석기로 제한하고 근거로 검증하는 설계
- AI, GPU, 로봇 기술을 원출처까지 조사하는 능력
- AI 서비스의 운영, 관측, 비용과 품질 관리

따라서 `rust-ai-system-lab`이 저수준 실행 원리를 배우는 축이라면,
`tech-radar-agent`는 Rust로 실제 AI 시스템을 설계하고 운영하는 축이 된다.

## 12. 다음 결정

원출처 조사 기능을 시작할 때 다음 세 가지를 결정한다.

1. 첫 번째 LLM API
2. 첫 번째 검색 provider
3. MVP에서 지원할 기사 출처 범위

기본 제안은 URL 수동 입력, 검색 provider 한 개, Markdown과 SQLite 출력으로 시작하는
것이다. RSS 자동 수집은 URL 하나의 end-to-end 조사가 통과한 뒤 추가한다.
