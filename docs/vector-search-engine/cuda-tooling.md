# CUDA Rust 도구 선택

문서 기준일: 2026-11-05

CUDA Rust 도구는 다음 두 종류를 구분해야 한다.

1. CPU에서 실행되는 Rust 프로그램이 CUDA Driver와 GPU를 제어하는 도구
2. GPU에서 실행되는 kernel 자체를 Rust로 작성하고 컴파일하는 도구

둘은 같은 역할이 아니다. Host wrapper만 사용하면 GPU 메모리 할당과 기존 kernel
실행은 가능하지만, 그것만으로 Rust kernel을 컴파일할 수 있는 것은 아니다.

## 1. 주 경로: NVIDIA CUDA Rust

NVIDIA 공식 [`NVIDIA/cuda-rust`](https://github.com/NVIDIA/cuda-rust)는 host
runtime과 두 가지 Rust kernel 프로그래밍 모델을 함께 제공한다.

### Host 측 도구

| 구성요소 | 역할 |
|---|---|
| `cuda-bindings` | CUDA Driver API의 Rust binding |
| `cuda-core` | context, device buffer, stream, event 등 공통 runtime |
| `cuda-async` | 비동기 GPU 작업과 조합 가능한 device operation |

Rust 프로그램에서 GPU 선택, 메모리 할당, Host↔Device 복사, kernel 실행과 동기화를
담당한다.

### GPU kernel 작성 도구

#### `cuda-oxide` — 주 학습 도구

- 전통적인 CUDA SIMT 모델을 Rust로 표현한다.
- thread, block, grid와 index 계산을 직접 다룬다.
- Rust kernel을 PTX로 컴파일한다.
- CUDA의 실행 방식과 메모리 구조를 학습하기 좋다.

이 과정은 GPU 계산 방식의 이해가 목표이므로 `cuda-oxide`를 먼저 사용한다. 현재
공식 설치 문서의 주요 요구사항은 Linux, Ampere 이상(`sm_80+`), Driver 580 이상,
CUDA Toolkit 13.0 이상과 저장소가 고정한 Rust/LLVM/Clang toolchain이다.

#### `cutile-rs` — 후반 비교 학습

- 개별 thread보다 tensor tile 단위로 kernel을 작성한다.
- 실제 thread 배치는 compiler가 담당한다.
- 행렬 및 tensor 연산을 더 높은 수준에서 표현한다.
- Rust ownership을 GPU 실행 경계까지 적용한다.

기본 SIMT와 메모리 구조를 익힌 뒤 같은 연산을 Tile 방식으로 비교할 때 사용한다.

NVIDIA는 두 도구 모두 아직 초기 단계이며 버그, 미완성 기능, API 변경 가능성이
있다고 명시한다. 회사 제품의 기본 의존성으로 바로 채택하지 않고 독립 실습에만
사용한다.

## 2. 비교 도구: `cudarc`

[`cudarc`](https://github.com/chelsea0x3b/cudarc)는 커뮤니티가 관리하는 Rust CUDA
wrapper다. CUDA Driver, NVRTC, cuBLAS, cuDNN, NCCL, CUPTI와 NVTX 등을 지원한다.

기존 CUDA 라이브러리를 Rust 서비스에서 호출할 때 유용하지만 `cudarc` 자체가
Rust kernel compiler인 것은 아니다. NVRTC 예시는 Rust 문자열 안의 CUDA C++
kernel을 runtime에 컴파일하는 방식이다. 이 과정에서는 host 생태계를 비교하는
참고 자료로만 사용한다.

## 3. 참고 도구: Rust-GPU `rust-cuda`와 `cust`

[`Rust-GPU/rust-cuda`](https://github.com/Rust-GPU/rust-cuda)는 `cust` host API와
Rust→PTX 도구를 제공하는 커뮤니티 프로젝트다. 최근 개발이 재개됐지만 공식
가이드도 초기 개발 상태와 변경 가능성을 경고한다.

NVIDIA가 통합된 공식 저장소를 제공하므로 신규 학습은 `NVIDIA/cuda-rust`를
기준으로 한다. `cust`는 기존 Rust CUDA 프로젝트를 읽을 때 참고한다.

## 최종 선택

```text
GPU 개념과 저수준 kernel 학습  → cuda-oxide
Rust host runtime               → cuda-core / cuda-async
Tile 방식 비교                  → cutile-rs
CUDA 라이브러리 wrapper 비교    → cudarc
기존 커뮤니티 코드 참고         → rust-cuda / cust
```

## 공식 자료

- [NVIDIA CUDA Rust](https://developer.nvidia.com/cuda/rust)
- [NVIDIA CUDA Rust GitHub](https://github.com/NVIDIA/cuda-rust)
- [cuda-oxide 설치 문서](https://github.com/NVIDIA/cuda-rust/blob/main/cuda-oxide/cuda-oxide-book/getting-started/installation.md)
- [NVIDIA CUDA Programming Guide](https://docs.nvidia.com/cuda/cuda-programming-guide/index.html)
- [NVIDIA Nsight Compute](https://docs.nvidia.com/nsight-compute/)
