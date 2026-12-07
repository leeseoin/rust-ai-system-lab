# Vector Search Engine 설계

## 목표

Rust로 벡터 검색 엔진을 만들고, 동일한 검색 연산을 단일 CPU, 멀티스레드, SIMD,
CUDA GPU로 구현해 정확성과 성능을 비교한다.

최종적으로 `tech-radar-agent`가 만든 기사 임베딩을 저장하고 질문과 가장 유사한 문서
Top-K를 반환한다.

## 핵심 흐름

```text
질문 벡터 1개
→ 저장된 문서 벡터 N개와 cosine similarity 계산
→ 점수 내림차순 정렬 또는 Top-K 선택
→ 가장 관련 있는 문서 K개 반환
```

## 구현 순서

1. 읽기 쉬운 단일 스레드 CPU 기준 구현
2. 정확성 테스트와 오류 처리
3. 입력 크기별 Release benchmark
4. Rayon 멀티스레드 구현
5. SIMD 구현
6. CUDA GPU 구현
7. Agent embedding과 연결

모든 최적화 구현은 CPU 기준 구현과 허용 오차 안에서 같은 결과를 반환해야 한다.

## 범위

초기 범위는 다음과 같다.

- `f32` 벡터
- dot product, norm, cosine similarity
- 여러 문서 벡터에 대한 Top-K 검색
- 재현 가능한 benchmark
- CPU와 GPU backend 비교

초기 범위에 포함하지 않는 항목은 다음과 같다.

- 분산 검색
- 상용 vector database 호환성
- HNSW, IVF 등의 근사 최근접 이웃 알고리즘
- 영구 저장소 최적화
- 실제 embedding 모델 실행

## 완료 기준

- CPU 기준 구현과 단위 테스트가 통과한다.
- 입력 오류와 0 벡터를 명시적으로 처리한다.
- 입력 크기별 benchmark 조건과 결과가 기록돼 있다.
- 각 backend가 같은 결과를 반환한다.
- GPU의 kernel 시간과 end-to-end 시간을 구분한다.
- Agent가 검색 API를 호출해 관련 문서 Top-K를 받을 수 있다.
