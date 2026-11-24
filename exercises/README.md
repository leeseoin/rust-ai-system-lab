# 실습 디렉터리

계획 검토가 끝난 뒤 단계별 Cargo 프로젝트를 이곳에 만든다. 아직 생성하지 않는다.

```text
exercises/
├── 01-cpu-vector-add/
├── 02-cpu-benchmark/
├── 03-gpu-example/
├── 04-rust-gpu-vector-add/
├── 05-memory-access/
├── 06-tile-comparison/
├── 07-profiling/
└── 08-fused-affine-relu/
```

## 실습 원칙

- 완성 코드를 먼저 붙여넣지 않는다.
- 한 번에 개념 하나와 작은 코드 조각만 작성한다.
- 실행 전 예상 결과를 먼저 적는다.
- CPU reference를 correctness 기준으로 사용한다.
- Debug와 Release build를 구분한다.
- 성능 수치에는 GPU, Driver, CUDA, 입력 크기와 측정 방법을 함께 기록한다.
- 회사 코드, 모델, 데이터, 인증정보를 사용하지 않는다.
