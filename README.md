# Rust AI Systems Lab

Rust로 AI 시스템의 애플리케이션 계층과 저수준 연산 계층을 함께 배우고 구현하는
개인 학습 프로젝트다.

문법이나 CUDA API를 따로 암기하는 대신, 실제로 연결되는 두 프로젝트를 만든다.

1. `vector-search-engine`: 벡터 검색을 CPU에서 구현하고 GPU까지 최적화한다.
2. `tech-radar-agent`: 기술 기사를 수집하고 원출처와 근거를 조사한다.

최종적으로 기술 리서치 에이전트가 생성한 기사 임베딩을 직접 만든 벡터 검색 엔진에
저장하고 검색하는 시스템을 목표로 한다.

## 전체 구조

```text
tech-radar-agent
        │
        │ 기사·논문 임베딩 저장 및 검색
        ▼
vector-search-engine
        │
        ├── 단일 CPU 구현
        ├── 멀티스레드 구현
        ├── SIMD 구현
        └── CUDA GPU 구현
```

두 프로젝트는 독립적으로 실행하고 검증할 수 있어야 한다. 연결은 각 프로젝트의
기본 기능과 테스트가 완성된 뒤 진행한다.

## 1. Vector Search Engine

벡터 검색이라는 하나의 문제를 CPU부터 GPU까지 여러 방식으로 구현하고 비교한다.

### 문제 정의

```text
기사 벡터 N개 저장
→ 질문 벡터와 각 기사의 유사도 계산
→ 가장 관련 있는 기사 Top-K 반환
```

초기에는 실제 AI 모델 없이 작은 `Vec<f32>`와 생성한 테스트 데이터로 시작한다.

### 학습 순서

```text
Rust 변수, 함수, Vec, slice
→ dot product
→ cosine similarity
→ 여러 벡터 순차 검색
→ Top-K 선택
→ 정확성 테스트
→ Release benchmark
→ CPU 멀티스레드
→ SIMD
→ CUDA kernel
→ CPU와 GPU 결과 및 성능 비교
```

### 완료 목표

- CPU 기준 구현과 단위 테스트가 있다.
- 같은 입력에 대해 모든 backend가 허용 오차 안에서 같은 결과를 반환한다.
- 입력 크기와 측정 조건을 포함한 benchmark 결과가 있다.
- CPU와 GPU 중 어느 쪽이 유리한지 측정값으로 설명할 수 있다.

## 2. Tech Radar Agent

관심 기술 기사를 발견하고, 기사에 포함된 기술 주장을 논문·공식 문서·GitHub
저장소까지 역추적해 근거가 있는 기술 브리핑을 생성한다.

### 처리 흐름

```text
기사 URL 또는 관심 주제 입력
→ 본문과 metadata 추출
→ 기술 주장과 고유명사 식별
→ 논문·공식 문서·코드 검색
→ 주장과 근거 연결
→ 사실·보도·추론·미확인 분류
→ Markdown 기술 브리핑 생성
```

### 개발 순서

```text
단일 URL을 받는 CLI
→ HTTP 요청과 HTML 추출
→ 구조화된 JSON 출력
→ SQLite 저장
→ 원출처 검색과 주장 검증
→ Markdown 보고서
→ RSS 기반 자동 수집
→ Vector Search Engine 연결
```

### 완료 목표

- 기사 URL 하나를 end-to-end로 처리한다.
- 기사 요약이 아니라 원 논문과 공식 코드까지 연결한다.
- 확인된 사실과 에이전트의 해석을 구분한다.
- 실패한 출처가 있어도 원인과 부분 결과를 남긴다.

## 두 프로젝트가 연결되는 방식

에이전트는 기사와 논문의 임베딩을 생성한다. Vector Search Engine은 이 벡터를 저장하고
질문과 의미가 가까운 자료를 찾는다.

예를 들어 다음 질문을 처리할 수 있어야 한다.

```text
"Mac mini에서 로봇을 제어한 연구와 관련된 자료를 찾아줘."
```

```text
질문 embedding 생성
→ 저장된 기사 embedding과 cosine similarity 계산
→ Top-K 문서 선택
→ 원출처와 근거를 포함한 답변 생성
```

## 저장소 구조

```text
rust-ai-system-lab/
├── AGENTS.md
├── README.md
├── docs/
│   ├── vector-search-engine/
│   └── tech-radar-agent/
├── exercises/
├── vector-search-engine/     # 현재 진행 중
└── tech-radar-agent/         # 로드맵만 작성, 코드는 시작 전
```

## 학습 및 구현 원칙

각 작업은 다음 순서로 진행한다.

```text
문제와 예상 결과 작성
→ 10~20줄의 작은 코드 직접 작성
→ Debug build로 정확성 확인
→ 단위 테스트 추가
→ Release build로 성능 측정
→ 결과와 오류 기록
→ 다음 한 가지 작업 결정
```

- 완성 코드를 먼저 복사하지 않는다.
- correctness를 확인하기 전에 성능을 측정하지 않는다.
- CPU 기준 구현을 GPU 결과의 정답으로 사용한다.
- Debug 결과로 성능 결론을 내리지 않는다.
- benchmark에는 하드웨어, 입력 크기, build mode와 측정 방법을 기록한다.
- 회사 코드, 모델, 데이터와 인증정보는 사용하지 않는다.

## 현재 우선순위

현재 `vector-search-engine`의 1단계를 진행한다.

```text
첫 과제: 두 Vec<f32>의 dot product 계산
첫 테스트: [1, 2, 3] · [10, 20, 30] = 140
```

dot product를 직접 구현하고 설명할 수 있게 된 뒤 cosine similarity로 확장한다.
`tech-radar-agent` 구현은 기본 Rust 문법과 오류 처리에 익숙해진 뒤 시작한다.

- [Vector Search Engine 로드맵](docs/vector-search-engine/roadmap.md)
- [Vector Search Engine 진행 기록](docs/vector-search-engine/progress.md)

## 문서

- [전체 문서 안내](docs/README.md)
- [Vector Search Engine 설계](docs/vector-search-engine/design.md)
- [Vector Search Engine 로드맵](docs/vector-search-engine/roadmap.md)
- [Vector Search Engine 진행 기록](docs/vector-search-engine/progress.md)
- [학습 환경 확인표](docs/vector-search-engine/environment.md)
- [CUDA Rust 도구 선택](docs/vector-search-engine/cuda-tooling.md)
- [기술 뉴스 리서치 에이전트 설계안](docs/tech-radar-agent/design.md)
- [기술 뉴스 리서치 에이전트 로드맵](docs/tech-radar-agent/roadmap.md)
- [기술 뉴스 리서치 에이전트 진행 기록](docs/tech-radar-agent/progress.md)
- [실습 운영 원칙](exercises/README.md)
