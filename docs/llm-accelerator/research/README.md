# 연구 노트 · Qwen3-8B 메모리 계산

**첫 질문은 “8B 모델을 BF16으로 올리면 왜 약 16GB가 필요할까?”다.**

## 1. 모델 이름으로 어림하고, 실제 개수로 검산하기

`8B`에서 B는 10억을 뜻하는 billion이다. 이름은 파라미터 수를 반올림한 표현이다.
BF16은 숫자 하나에 16비트, 즉 2바이트를 쓴다. 따라서 80억 개로 어림하면 160억 바이트다.

| 무엇을 확인하나 | 확인한 값 | 근거 |
|---|---:|---|
| BF16으로 저장한 파라미터 수 | 8,190,735,360개 | [Hugging Face 모델 메타데이터](https://huggingface.co/api/models/Qwen/Qwen3-8B)의 `safetensors.parameters.BF16` |
| 텐서 데이터의 크기 | 16,381,470,720바이트 | [가중치 인덱스](https://huggingface.co/Qwen/Qwen3-8B/blob/main/model.safetensors.index.json)의 `metadata.total_size` |

**1회차 힌트** · 개수와 숫자 하나의 크기를 서로 다른 변수에 담는다. 개수부터 이미 32비트 부호 없는 정수의 최댓값을 넘으므로 Rust에서는 `u64`로 시작한다.
결과를 바이트로 먼저 확인하고 GB로 바꾼다. 1GB는 1,000,000,000바이트, 1GiB는 1,073,741,824바이트다.
같은 가중치가 약 16.38GB 또는 15.26GiB로 보인다. 다운로드 파일에는 헤더도 들어가며 실행 중에는 다른 메모리도 필요하다.

## 2. 설정에서 KV 캐시 계산에 필요한 값 찾기

[고정한 리비전의 config.json](https://huggingface.co/Qwen/Qwen3-8B/blob/b968826d9c46dd6066d109eabc6255188de91218/config.json)에서 가져온 값이다.

| 설정 | 값 | 무엇을 뜻하나 |
|---|---:|---|
| `num_hidden_layers` | 36 | 같은 토큰의 KV를 저장하는 Transformer 층 수 |
| `num_attention_heads` | 32 | 질의(Query) 헤드 수 |
| `num_key_value_heads` | 8 | 각 층에서 저장하는 Key 헤드 수와 Value 헤드 수 |
| `head_dim` | 128 | 헤드당 벡터 길이 |
| `torch_dtype` | bfloat16 | 가중치 자료형. 이번 실험에서는 KV도 BF16으로 맞춘다. |

이 모델은 여러 Query 헤드가 KV 헤드를 공유하는 GQA 구조다. 따라서 저장량을 셀 때는 8을 쓴다.
32를 쓰면 예상량이 네 배로 커진다. [Qwen3 모델 카드](https://huggingface.co/Qwen/Qwen3-8B)에서 헤드 구성을 확인할 수 있다.

## 3. 이전 토큰 정보를 얼마나 저장할까?

한 요청, GPU 한 장, 전체 레이어에 BF16 KV를 저장하는 경우를 계산한다. K와 V를 따로 저장하므로 두 묶음이다.

```text
토큰당 KV 바이트 = 층 수 × K와 V 두 묶음 × KV 헤드 수 × 헤드 길이 × 원소당 바이트
                 = 36 × 2 × 8 × 128 × 2
                 = 147,456바이트 = 144KiB
```

| 입력 토큰 수 | 입력 부분의 KV 이론값 |
|---:|---:|
| 512 | 72MiB |
| 2,048 | 288MiB |
| 4,096 | 576MiB |
| 8,192 | 1,152MiB |

1KiB는 1,024바이트이고 1MiB는 1,024KiB다. 이 표는 **입력만 저장했을 때**의 값이다.
생성 중 늘어나는 토큰, 캐시 블록의 빈 공간, 모델 가중치, 임시 계산 공간, 서버가 확보한 여유 공간은 빠져 있다.
실제 수치는 [기준 실험](../experiments/01-input-length.md)에서 별도로 측정한다.

## 후속 연구 자료

첫 실험에서 어떤 질문이 남았는지에 따라 고른다.

- 긴 입력에서 토큰 생성이 느려졌다면 [Flash-Decoding](https://pytorch.org/blog/flash-decoding/)에서 KV 구간을 병렬로 읽는 방식을 살펴본다.
- GPU 메모리가 부족하다면 [KV 캐시 오프로딩](https://huggingface.co/docs/transformers/en/kv_cache)에서 메모리 절감과 전송 시간의 관계를 확인한다.
- 이기종 GPU 실험을 시작하면 [HexGen](https://proceedings.mlr.press/v235/jiang24f.html)에서 장치마다 연산을 다르게 배분하는 이유를 찾아본다.

새 연구 노트에는 질문, 출처와 버전, 확인한 사실, 가설과 검증 방법을 나눠 쓴다. 수치는 적용 조건과 함께 기록한다.

[로드맵으로 돌아가기](../roadmap.md)
