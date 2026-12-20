# LLMA 개발하면서 중요한 LLM 개념들

Qwen3-8b 허깅 페이스에서 config.json을 보면 하단 네개를 중점적으로 봐야함

> 참조사이트: https://huggingface.co/Qwen/Qwen3-8B/blob/main/config.json

| 설정                |  값 | 의미                |
| ------------------- | --: | ------------------- |
| num_hidden_layers   |  36 | Transformer 층 개수 |
| num_attention_heads |  32 | Query 헤드 개수     |
| num_key_value_heads |   8 | KV 헤드 개수        |
| head_dim            | 128 | 헤드 하나의 차원    |
