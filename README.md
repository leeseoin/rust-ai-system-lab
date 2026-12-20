# Rust AI Systems Lab

Rust로 LLM 추론의 병목을 찾고, 직접 만든 가속 모듈이 응답 시간과 메모리 사용량을 얼마나 바꾸는지 검증한다.
첫 연구 대상은 **A100 80GB 한 장에서 vLLM 0.35.0으로 실행하는 Qwen3-8B**다.

## 지금 시작할 곳

**첫 과제는 맥에서 Qwen3-8B의 가중치 용량을 계산하는 것**이다. 모델을 내려받거나 GPU를 빌릴 필요가 없다.
[첫 실습 준비](docs/llm-accelerator/environment.md)에서 `llm-accelerator` 프로젝트를 직접 만든다.
첫 결과물은 입력 길이별 메모리 예상치를 보여 주는 LLM Memory Analyzer다.

| 진행 순서 | 확인할 질문 | 참고 문서 |
|---|---|---|
| NOW · 맥에서 계산 | 8B 모델의 가중치는 몇 바이트이고, 토큰이 늘면 메모리는 얼마나 더 필요할까? | [회차별 로드맵](docs/llm-accelerator/roadmap.md) · [학습 기록](docs/llm-accelerator/study-progress.md) |
| NEXT · A100에서 측정 | 입력이 길어질 때 첫 응답과 이후 토큰 생성 중 어디가 더 느려질까? | [실행 환경](docs/llm-accelerator/environment.md) · [기준 실험](docs/llm-accelerator/experiments/01-input-length.md) |
| LATER · 가속 검증 | 같은 결과를 내면서 시간이나 메모리를 줄일 수 있을까? | [연구 설계](docs/llm-accelerator/design.md) · [연구 노트](docs/llm-accelerator/research/README.md) |

## 이전 프로젝트

[벡터 검색](docs/vector-search-engine/study-progress.md)은 기사 세 개를 비교하는 2회차에서 잠시 멈췄다.
[기술 기사 에이전트](docs/tech-radar-agent/roadmap.md)는 설계만 해 둔 상태다. 둘 다 가속기 실습을 시작하기 전에 마칠 필요가 없다.

[전체 문서 안내](docs/README.md) · [학습 및 작업 원칙](AGENTS.md)
