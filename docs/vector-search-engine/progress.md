# Vector Search Engine Progress

## 현재 상태

- 현재 단계: 1단계 — Rust 기초와 검색 수학
- 마지막 완료 항목: `Vec<f32>` 두 개 선언 및 출력
- 다음 작업: `dot_product(a: &[f32], b: &[f32]) -> f32` 구현

상세 체크리스트는 [roadmap.md](roadmap.md)를 기준으로 한다.

## 2026-11-24

학습 시간: 미기록

오늘 직접 작성한 것:

- `vector-search-engine` Cargo binary 프로젝트 생성
- `Vec<f32>` 타입의 `a`, `b` 선언
- 두 벡터를 debug 형식으로 출력

실제 결과:

```text
a = [1.0, 2.0, 3.0]
b = [10.0, 20.0, 30.0]
```

확인한 개념:

- `cargo run`의 compile 및 실행 흐름
- `Vec<f32>`와 `vec!` macro
- `sed -n '1,80p'`를 이용한 파일 일부 출력

다음에 할 한 가지:

- 두 slice를 입력받는 dot product 함수 작성

## 학습일 기록 형식

```text
날짜:
학습 시간:
오늘 직접 작성한 것:
실제 결과 또는 오류:
알게 된 것:
다음에 할 한 가지:
```
