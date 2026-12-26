# Rust로 배우는 CUDA — 12주 학습 계획

## 일정 기준

- 하루 1시간
- 주 6일 학습, 1일 복습과 밀린 과제 보충
- 총 12주, 예상 72~84시간

한 시간은 `10분 복습 → 35분 개념 학습과 코드 작성 → 10분 실행 기록 → 5분 다음 작업 결정`으로
사용한다. 일정이 밀리면 단계를 생략하지 않고 종료일을 늦춘다.

## 0단계 — 환경 확정과 기준 측정

기간: 1주차 전반

### 학습 목표

- 학습용 RunPod를 기존 vLLM 환경과 분리한다.
- GPU, Driver, CUDA Toolkit, Compute Capability의 차이를 설명한다.
- 재현 가능한 환경 정보를 기록한다.

### 필요한 개념

- Host와 Device
- NVIDIA Driver와 CUDA Toolkit
- GPU architecture와 Compute Capability
- Container의 CUDA library와 host Driver 관계

### 작은 실습

- `nvidia-smi`에서 GPU, Driver, VRAM을 찾아 기록한다.
- `nvcc --version`과 `nvidia-smi`의 CUDA 표기가 다른 이유를 한 문장으로 쓴다.

### 완료 기준

- [ ] `environment.md`의 환경 정보가 채워져 있다.
- [ ] GPU 이름과 Compute Capability를 확인했다.
- [ ] Driver와 Toolkit의 역할을 구분해 설명할 수 있다.

## 1단계 — Rust 기초와 첫 CPU 배열 덧셈

기간: 1주차 후반~2주차

### 학습 목표

- Cargo 프로젝트의 build/run/test 흐름을 익힌다.
- ownership과 borrowing을 배열 처리에 필요한 수준으로 이해한다.
- 두 CPU 배열을 더하고 결과를 직접 검증한다.

### 필요한 개념

- 변수와 `usize`, `f32`
- `Vec<T>`, `&[T]`, `&mut [T]`
- 함수, 반복문, iterator
- ownership과 borrow
- `Result`, `assert_eq!`, 단위 테스트

### 첫 실습

한 번에 완성하지 않고 다음 순서로 직접 작성한다.

1. Cargo binary 프로젝트를 만든다.
2. 길이가 같은 `Vec<f32>` 두 개를 선언한다.
3. 결과 vector를 만든다.
4. `for`와 index로 원소를 하나씩 더한다.
5. 예상 결과와 실제 출력을 비교한다.
6. 길이가 다르면 실패하게 한다.
7. 함수로 분리한다.
8. 단위 테스트를 작성한다.

### 완료 기준

- [ ] 도움 없이 element-wise addition을 작성한다.
- [ ] 입력을 borrow하고 새 `Vec`을 반환하는 이유를 설명한다.
- [ ] 정상 입력과 길이가 다른 입력을 테스트한다.
- [ ] `cargo fmt`, `cargo clippy`, `cargo test`가 통과한다.

## 2단계 — CPU 배열 연산과 측정 습관

기간: 3주차

### 학습 목표

- 입력 크기에 따른 CPU 시간을 확인한다.
- correctness를 확인한 뒤 성능을 측정하는 습관을 만든다.

### 필요한 개념

- Debug와 Release build
- `std::time::Instant`
- warm-up, 반복 측정, 중앙값
- allocation 비용과 cache locality

### 작은 실습

- 길이 1천, 1백만, 1천만 배열을 측정한다.
- Debug와 Release를 비교한다.
- 결과 vector를 매번 만드는 방식과 재사용하는 방식을 비교한다.

### 완료 기준

- [ ] 최소 5회 반복한 중앙값을 표로 남긴다.
- [ ] Debug 결과를 성능 결론으로 쓰면 안 되는 이유를 설명한다.
- [ ] 측정 조건과 입력 크기를 결과와 함께 기록한다.

## 3단계 — GPU 실행 모델과 제공된 Rust kernel 실행

기간: 4~5주차

### 학습 목표

- Rust host 코드와 GPU kernel의 역할을 구분한다.
- 공식 `cuda-oxide` vector-add 예제를 빌드하고 실행한다.
- Host→Device→Kernel→Host 흐름을 추적한다.

### 필요한 개념

- CUDA context와 device
- Host memory와 Device memory
- PTX와 kernel module
- kernel launch와 synchronization
- thread, block, grid의 개요

### 작은 실습

- 공식 `vecadd` 예제를 수정하지 않고 실행한다.
- 단계별 데이터 위치를 CPU RAM 또는 GPU VRAM으로 표시한다.
- GPU 결과를 CPU reference와 비교한다.

### 완료 기준

- [ ] 공식 예제가 선택한 GPU에서 통과한다.
- [ ] host 코드와 device 코드를 구분한다.
- [ ] 메모리 복사 두 번과 kernel 실행 한 번의 순서를 설명한다.
- [ ] 동기화가 필요한 이유를 설명한다.

## 4단계 — 첫 Rust GPU kernel 직접 작성

기간: 6~7주차

### 학습 목표

- CPU vector addition을 Rust GPU kernel로 옮긴다.
- 각 GPU thread가 담당하는 원소를 이해한다.

### 필요한 개념

- SIMT
- thread/block/grid index
- global index 계산
- launch configuration과 bounds check

### 작은 실습

1. kernel signature부터 직접 작성한다.
2. 한 thread가 한 원소를 더하게 한다.
3. 길이가 block 크기의 배수가 아닌 입력을 시험한다.
4. CPU 결과와 모든 원소를 비교한다.

### 완료 기준

- [ ] Rust로 vector-add kernel을 직접 작성한다.
- [ ] 임의 길이 입력에서 CPU 결과와 일치한다.
- [ ] block과 grid 크기를 계산할 수 있다.
- [ ] bounds check를 제거했을 때의 문제를 설명한다.

## 5단계 — GPU 메모리와 병렬 처리

기간: 8~9주차

### 학습 목표

- GPU가 빠른 조건과 느린 조건을 구분한다.
- 계산과 데이터 복사 시간을 별도로 생각한다.
- global memory 접근 패턴의 영향을 관찰한다.

### 필요한 개념

- global, shared, register memory
- coalesced access
- warp와 divergence
- memory bandwidth와 arithmetic intensity
- asynchronous execution과 stream 기초

### 작은 실습

- 연속 접근과 stride 접근을 비교한다.
- 작은 배열과 큰 배열에서 CPU/GPU 시간을 비교한다.
- kernel 시간과 전체 왕복 시간을 따로 기록한다.
- 선택 과제로 shared-memory reduction 예제 구조를 그린다.

### 완료 기준

- [ ] 작은 입력에서 GPU가 느릴 수 있는 이유를 설명한다.
- [ ] transfer와 kernel 시간을 분리한다.
- [ ] coalescing과 divergence를 예로 설명한다.
- [ ] 입출력 buffer의 대략적인 VRAM 사용량을 계산한다.

## 6단계 — Tile 방식과 행렬 연산

기간: 10주차

### 학습 목표

- SIMT와 Tile 모델의 차이를 이해한다.
- `cutile-rs`의 작은 tile 연산을 실행한다.

### 필요한 개념

- tensor, shape, stride와 tile
- tile partition
- compiler가 thread 배치를 담당한다는 의미

### 작은 실습

- 같은 element-wise 연산의 SIMT와 Tile 버전을 나란히 읽는다.
- 개발자가 직접 결정하는 항목을 표로 비교한다.

### 완료 기준

- [ ] SIMT와 Tile의 차이를 자신의 말로 설명한다.
- [ ] 각각이 적합한 상황을 하나씩 제시한다.
- [ ] 제공된 `cutile-rs` 예제 결과를 검증한다.

## 7단계 — 성능 측정과 프로파일링

기간: 11주차

### 학습 목표

- 추측이 아닌 측정값으로 병목을 판단한다.
- end-to-end 시간과 순수 kernel 시간을 구분한다.
- Nsight Systems와 Nsight Compute의 역할을 구분한다.

### 필요한 개념

- CUDA Event
- throughput과 latency
- memory-bound와 compute-bound
- occupancy의 의미와 profiler overhead

### 작은 실습

- CPU/GPU vector addition을 여러 크기로 측정한다.
- Nsight Systems에서 copy와 kernel timeline을 확인한다.
- Nsight Compute로 kernel 하나의 기본 metric을 수집한다.

### 완료 기준

- [ ] 입력 크기별 비교 표가 있다.
- [ ] GPU가 이득을 보기 시작하는 대략적인 크기를 찾는다.
- [ ] 병목을 kernel, transfer, launch overhead 중 하나로 분류한다.
- [ ] 측정 방법을 수치와 함께 기록한다.

## 8단계 — 독립 미니 프로젝트

기간: 12주차

### 프로젝트: Fused Affine + ReLU

CPU와 Rust GPU kernel로 다음을 구현한다.

```text
y[i] = max(0, scale * x[i] + bias)
```

LLM, OCR, ASR 제품 코드는 사용하지 않고 독립된 `Vec<f32>` 입력만 사용한다.

### 학습 목표

- correctness, memory, launch, measurement를 하나로 연결한다.
- 같은 기능의 CPU와 GPU 구현을 비교한다.

### 작은 실습

1. CPU reference와 단위 테스트
2. Rust GPU kernel
3. 여러 입력 크기의 결과 검증
4. kernel-only와 end-to-end 측정
5. Nsight timeline 확인
6. 결과 보고서 작성

### 완료 기준

- [ ] CPU와 GPU 결과가 허용 오차 내에서 일치한다.
- [ ] 길이가 다양한 입력과 음수, 0, 양수가 포함된 입력을 검증한다.
- [ ] 재현 가능한 실행 방법이 README에 있다.
- [ ] GPU가 빠른 구간과 느린 구간을 설명한다.
- [ ] 다음 최적화 후보를 측정 근거와 함께 제시한다.

## 12주 이후 확장

- shared-memory reduction
- matrix multiplication과 tiling
- pinned memory와 async copy
- CUDA Graph와 여러 stream
- multi-GPU와 peer-to-peer memory
- Rust에서 cuBLAS/cuDNN 호출
- NVML/DCGM 기반 Rust GPU 상태 수집기

회사 제품이나 추론 엔진 연동은 이 과정을 완료한 뒤 별도 계획으로 수립한다.
