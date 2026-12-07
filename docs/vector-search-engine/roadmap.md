# Vector Search Engine Roadmap

이 파일은 다음 작업을 결정하는 기준이다. 실제 코드와 실행 결과가 확인된 뒤에만
체크박스를 완료한다.

## 1단계: Rust 기초와 검색 수학

- [x] Cargo binary 프로젝트 생성
- [x] 기본 `Hello, world!` 실행
- [x] `Vec<f32>` 두 개 선언 및 출력
- [ ] `dot_product(a: &[f32], b: &[f32]) -> f32` 구현
- [ ] dot product 정상 입력 단위 테스트
- [ ] 길이가 다른 입력 처리
- [ ] vector norm 구현 및 테스트
- [ ] cosine similarity 구현 및 테스트
- [ ] 0 벡터 처리
- [ ] `cargo fmt`, `cargo clippy`, `cargo test` 통과

## 2단계: 실제 벡터 검색

- [ ] 문서 ID와 벡터를 담는 구조체 정의
- [ ] 질문 벡터와 모든 문서 벡터의 유사도 계산
- [ ] 점수 내림차순 정렬
- [ ] Top-K 결과 반환
- [ ] 동점과 `K > 문서 수` 처리
- [ ] 테스트 데이터 1,000개 검색
- [ ] library와 binary 모듈 분리
- [ ] 파일 입력으로 테스트 벡터 불러오기

## 3단계: 성능 측정

- [ ] benchmark 조건과 출력 형식 정의
- [ ] 벡터 1,000개 측정
- [ ] 벡터 100,000개 측정
- [ ] 벡터 1,000,000개 측정
- [ ] Debug와 Release 결과 비교
- [ ] warm-up 후 반복 측정 및 중앙값 기록
- [ ] 벡터 차원에 따른 성능 비교
- [ ] 메모리 배치와 cache 영향 정리

## 4단계: CPU 병렬화와 SIMD

- [ ] 단일 스레드 CPU 기준 결과 고정
- [ ] Rayon 멀티스레드 구현
- [ ] 단일 CPU와 Rayon 결과 비교
- [ ] 단일 CPU와 Rayon 성능 비교
- [ ] SIMD 구현
- [ ] SIMD 결과 정확성 비교
- [ ] SIMD 성능 비교

## 5단계: CUDA GPU

- [ ] GPU, Driver, CUDA Toolkit과 Compute Capability 기록
- [ ] 공식 `cuda-oxide` 예제 실행
- [ ] Rust GPU dot product 구현
- [ ] Rust GPU cosine similarity 구현
- [ ] 임의 길이 입력과 bounds check 검증
- [ ] CPU와 GPU 결과의 허용 오차 검증
- [ ] Host-to-Device 시간 측정
- [ ] kernel 시간 측정
- [ ] Device-to-Host 시간 측정
- [ ] end-to-end 시간 측정
- [ ] 입력 크기별 CPU/GPU 교차점 기록

## 6단계: Tech Radar Agent 연결

- [ ] 기사 embedding 입력 형식 정의
- [ ] embedding과 문서 metadata 연결
- [ ] 질문 embedding으로 Top-K 검색
- [ ] 검색 결과를 Agent에 반환하는 API 정의
- [ ] end-to-end 통합 테스트
- [ ] 재현 가능한 실행 방법 문서화
