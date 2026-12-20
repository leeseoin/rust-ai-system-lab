# 실습 디렉터리

이 디렉터리는 개념 하나를 확인하고 버릴 수 있는 작은 실습에 사용한다.
[가속기 연구](../docs/llm-accelerator/roadmap.md)의 메모리 계산기는 사용자가 직접 만드는
`llm-accelerator/` 프로젝트에서 구현하고, 실험 결과는 [실험 기록](../docs/llm-accelerator/experiments/README.md)에 남긴다.

## 실습 원칙

- 완성 코드를 먼저 붙여넣지 않는다.
- 한 번에 개념 하나와 작은 코드 조각만 작성한다.
- 실행 전 예상 결과를 먼저 적는다.
- CPU reference를 correctness 기준으로 사용한다.
- Debug와 Release build를 구분한다.
- 성능 수치에는 GPU, Driver, CUDA, 입력 크기와 측정 방법을 함께 기록한다.
- 회사 코드, 모델, 데이터, 인증정보를 사용하지 않는다.
