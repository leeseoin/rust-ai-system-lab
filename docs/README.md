# 문서 안내

현재 우선순위는 [저장소 첫 화면](../README.md)에서 확인한다. 각 프로젝트의 회차별 체크리스트는 해당 로드맵에서만 관리한다.

## LLM Accelerator (진행 중)

처음에는 [연구 설계](llm-accelerator/design.md)를 읽고, 다음부터는 [로드맵](llm-accelerator/roadmap.md)의 첫 미완료 회차와 [학습 기록](llm-accelerator/study-progress.md)을 함께 본다.

| 궁금한 점 | 문서 |
|---|---|
| 어떤 모델과 GPU, vLLM 버전을 쓰나? | [실행 환경](llm-accelerator/environment.md) |
| Qwen의 설정값으로 메모리를 어떻게 계산하나? | [모델과 메모리 연구 노트](llm-accelerator/research/README.md) |
| 무엇을 고정하고 무엇을 측정하나? | [첫 실험 계획과 결과표](llm-accelerator/experiments/01-input-length.md) |
| 다음 실험은 어떻게 기록하나? | [실험 기록 원칙](llm-accelerator/experiments/README.md) |

## Vector Search Engine (보류)

현재 코드는 기사 한 개의 점수를 출력한다. 아래 CUDA 자료는 벡터 연산 실습을 위한 별도 참고 자료다.

- [설계](vector-search-engine/design.md)
- [로드맵](vector-search-engine/roadmap.md)
- [진행 기록](vector-search-engine/study-progress.md)
- [환경 확인표](vector-search-engine/environment.md)
- [CUDA Rust 도구 선택](vector-search-engine/cuda-tooling.md)
- [기존 12주 CUDA 학습 계획](vector-search-engine/references/cuda-learning-plan.md)
- [실습 운영 원칙](../exercises/README.md)

## 기술 뉴스 리서치 에이전트 (보류)

관심 기술 기사를 수집하고 논문, 공식 문서, 코드까지 역추적하는 Rust 에이전트
프로젝트다. 재개하면 기사 URL 하나를 Markdown으로 저장하는 실습부터 시작한다.

- [설계안](tech-radar-agent/design.md)
- [로드맵](tech-radar-agent/roadmap.md)
- [진행 기록](tech-radar-agent/progress.md)
