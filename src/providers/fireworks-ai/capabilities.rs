//! Capabilities for fireworks_ai models.
//!
//! This module defines model types and their capabilities for fireworks_ai providers.
//! Users can implement additional traits on custom models.

use crate::core::capabilities::*;
use crate::model_capabilities;
use crate::providers::fireworks_ai::FireworksAi;

model_capabilities! {
    provider: FireworksAi,
    models: {
        ModelsDeepseekR10528 {
            model_name: "accounts/fireworks/models/deepseek-r1-0528",
            constructor_name: models_deepseek_r1_0528,
            display_name: "Deepseek R1 05/28",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsDeepseekV30324 {
            model_name: "accounts/fireworks/models/deepseek-v3-0324",
            constructor_name: models_deepseek_v3_0324,
            display_name: "Deepseek V3 03-24",
            capabilities: [TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsDeepseekV3p1 {
            model_name: "accounts/fireworks/models/deepseek-v3p1",
            constructor_name: models_deepseek_v3p1,
            display_name: "DeepSeek V3.1",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsDeepseekV3p2 {
            model_name: "accounts/fireworks/models/deepseek-v3p2",
            constructor_name: models_deepseek_v3p2,
            display_name: "DeepSeek V3.2",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsDeepseekV4p1Flash {
            model_name: "accounts/fireworks/models/deepseek-v4p1-flash",
            constructor_name: accounts_fireworks_models_deepseek_v4p1_flash,
            display_name: "DeepSeek V4.1 Flash",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsDeepseekV4p1Flash1017 {
            model_name: "accounts/fireworks/models/deepseek-v4p1-flash-1017",
            constructor_name: accounts_fireworks_models_deepseek_v4p1_flash_1017,
            display_name: "DeepSeek V4.1 Flash 1017",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsDeepseekV4p1Flash1214 {
            model_name: "accounts/fireworks/models/deepseek-v4p1-flash-1214",
            constructor_name: accounts_fireworks_models_deepseek_v4p1_flash_1214,
            display_name: "DeepSeek V4.1 Flash 1214",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsEmber1 {
            model_name: "accounts/fireworks/models/ember-1",
            constructor_name: accounts_fireworks_models_ember_1,
            display_name: "Ember-1",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsGlm4p5 {
            model_name: "accounts/fireworks/models/glm-4p5",
            constructor_name: models_glm_4p5,
            display_name: "GLM 4.5",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsGlm4p5Air {
            model_name: "accounts/fireworks/models/glm-4p5-air",
            constructor_name: models_glm_4p5_air,
            display_name: "GLM 4.5 Air",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsGlm4p6 {
            model_name: "accounts/fireworks/models/glm-4p6",
            constructor_name: models_glm_4p6,
            display_name: "GLM 4.6",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsGlm4p7 {
            model_name: "accounts/fireworks/models/glm-4p7",
            constructor_name: models_glm_4p7,
            display_name: "GLM 4.7",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsGlm5 {
            model_name: "accounts/fireworks/models/glm-5",
            constructor_name: models_glm_5,
            display_name: "GLM 5",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsGlm5p3 {
            model_name: "accounts/fireworks/models/glm-5p3",
            constructor_name: accounts_fireworks_models_glm_5p3,
            display_name: "GLM 5.3",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsGlm5p3Flash {
            model_name: "accounts/fireworks/models/glm-5p3-flash",
            constructor_name: accounts_fireworks_models_glm_5p3_flash,
            display_name: "GLM 5.3 Flash",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksModelsGlm5p4 {
            model_name: "accounts/fireworks/models/glm-5p4",
            constructor_name: accounts_fireworks_models_glm_5p4,
            display_name: "GLM-5.4",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsGptOss120b {
            model_name: "accounts/fireworks/models/gpt-oss-120b",
            constructor_name: models_gpt_oss_120b,
            display_name: "GPT OSS 120B",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsGptOss20b {
            model_name: "accounts/fireworks/models/gpt-oss-20b",
            constructor_name: models_gpt_oss_20b,
            display_name: "GPT OSS 20B",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsHy4Flash {
            model_name: "accounts/fireworks/models/hy4-flash",
            constructor_name: accounts_fireworks_models_hy4_flash,
            display_name: "Hy4 flash",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsHy4p1Flash {
            model_name: "accounts/fireworks/models/hy4p1-flash",
            constructor_name: accounts_fireworks_models_hy4p1_flash,
            display_name: "Hy4.1 flash",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsInkling2Mini {
            model_name: "accounts/fireworks/models/inkling-2-mini",
            constructor_name: accounts_fireworks_models_inkling_2_mini,
            display_name: "Inkling 2 Mini",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsInkling2Small {
            model_name: "accounts/fireworks/models/inkling-2-small",
            constructor_name: accounts_fireworks_models_inkling_2_small,
            display_name: "Inkling 2 Small",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsKimiK2Instruct {
            model_name: "accounts/fireworks/models/kimi-k2-instruct",
            constructor_name: models_kimi_k2_instruct,
            display_name: "Kimi K2 Instruct",
            capabilities: [TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsKimiK2Thinking {
            model_name: "accounts/fireworks/models/kimi-k2-thinking",
            constructor_name: models_kimi_k2_thinking,
            display_name: "Kimi K2 Thinking",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsKimiK2p5 {
            model_name: "accounts/fireworks/models/kimi-k2p5",
            constructor_name: models_kimi_k2p5,
            display_name: "Kimi K2.5",
            capabilities: [ImageInputSupport, ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksModelsKimiK3 {
            model_name: "accounts/fireworks/models/kimi-k3",
            constructor_name: accounts_fireworks_models_kimi_k3,
            display_name: "Kimi K3",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsKimiK3p1Pro {
            model_name: "accounts/fireworks/models/kimi-k3p1-pro",
            constructor_name: accounts_fireworks_models_kimi_k3p1_pro,
            display_name: "Kimi K3.1 Pro",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsKimiK3p2Flash {
            model_name: "accounts/fireworks/models/kimi-k3p2-flash",
            constructor_name: accounts_fireworks_models_kimi_k3p2_flash,
            display_name: "Kimi K3.2 Flash",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsMinimaxM2 {
            model_name: "accounts/fireworks/models/minimax-m2",
            constructor_name: models_minimax_m2,
            display_name: "MiniMax-M2",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsMinimaxM2p1 {
            model_name: "accounts/fireworks/models/minimax-m2p1",
            constructor_name: models_minimax_m2p1,
            display_name: "MiniMax-M2.1",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsMinimaxM2p5 {
            model_name: "accounts/fireworks/models/minimax-m2p5",
            constructor_name: models_minimax_m2p5,
            display_name: "MiniMax-M2.5",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsMinimaxM3 {
            model_name: "accounts/fireworks/models/minimax-m3",
            constructor_name: accounts_fireworks_models_minimax_m3,
            display_name: "MiniMax-M3",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksModelsMinimaxM3p1Flash {
            model_name: "accounts/fireworks/models/minimax-m3p1-flash",
            constructor_name: accounts_fireworks_models_minimax_m3p1_flash,
            display_name: "MiniMax-M3.1-Flash",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksModelsMinimaxM4 {
            model_name: "accounts/fireworks/models/minimax-m4",
            constructor_name: accounts_fireworks_models_minimax_m4,
            display_name: "MiniMax-M4",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsMuseSparkOpen {
            model_name: "accounts/fireworks/models/muse-spark-open",
            constructor_name: accounts_fireworks_models_muse_spark_open,
            display_name: "Muse Spark Open",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsNemotron3UltraNvfp4 {
            model_name: "accounts/fireworks/models/nemotron-3-ultra-nvfp4",
            constructor_name: accounts_fireworks_models_nemotron_3_ultra_nvfp4,
            display_name: "Nemotron 3 Ultra 550B A55B",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsNemotron3p5SuperVl {
            model_name: "accounts/fireworks/models/nemotron-3p5-super-vl",
            constructor_name: accounts_fireworks_models_nemotron_3p5_super_vl,
            display_name: "Nemotron 3.5 Super VL 120B A12B",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksModelsNemotronLightning3p530bA3b {
            model_name: "accounts/fireworks/models/nemotron-lightning-3p5-30b-a3b",
            constructor_name: accounts_fireworks_models_nemotron_lightning_3p5_30b_a3b,
            display_name: "Nemotron 3.5 Lightning 30B A3B",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsQwen3235bA22b {
            model_name: "accounts/fireworks/models/qwen3-235b-a22b",
            constructor_name: models_qwen3_235b_a22b,
            display_name: "Qwen3 235B-A22B",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        ModelsQwen3Coder480bA35bInstruct {
            model_name: "accounts/fireworks/models/qwen3-coder-480b-a35b-instruct",
            constructor_name: models_qwen3_coder_480b_a35b_instruct,
            display_name: "Qwen3 Coder 480B A35B Instruct",
            capabilities: [TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsQwen3p82p4tA95b {
            model_name: "accounts/fireworks/models/qwen3p8-2p4t-a95b",
            constructor_name: accounts_fireworks_models_qwen3p8_2p4t_a95b,
            display_name: "Qwen3.8 2.4T A95B",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsQwen3p8Max {
            model_name: "accounts/fireworks/models/qwen3p8-max",
            constructor_name: accounts_fireworks_models_qwen3p8_max,
            display_name: "Qwen3.8 Max",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsQwen4Max {
            model_name: "accounts/fireworks/models/qwen4-max",
            constructor_name: accounts_fireworks_models_qwen4_max,
            display_name: "Qwen4 Max",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsUltramarine1Flash {
            model_name: "accounts/fireworks/models/ultramarine-1-flash",
            constructor_name: accounts_fireworks_models_ultramarine_1_flash,
            display_name: "Ultramarine 1 Flash",
            capabilities: [ImageInputSupport, ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsUltramarine1FlashUs {
            model_name: "accounts/fireworks/models/ultramarine-1-flash-us",
            constructor_name: accounts_fireworks_models_ultramarine_1_flash_us,
            display_name: "Ultramarine 1 Flash",
            capabilities: [ImageInputSupport, ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksModelsUltramarine1p5Flash {
            model_name: "accounts/fireworks/models/ultramarine-1p5-flash",
            constructor_name: accounts_fireworks_models_ultramarine_1p5_flash,
            display_name: "Ultramarine 1.5 Flash",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekFlashLatest {
            model_name: "accounts/fireworks/routers/deepseek-flash-latest",
            constructor_name: accounts_fireworks_routers_deepseek_flash_latest,
            display_name: "DeepSeek Flash Latest",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1017Flex {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1017-flex",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1017_flex,
            display_name: "DeepSeek V4.1 Flash 1017 Flex",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1017FlexSpot {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1017-flex-spot",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1017_flex_spot,
            display_name: "DeepSeek V4.1 Flash 1017 Flex Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1017Spot {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1017-spot",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1017_spot,
            display_name: "DeepSeek V4.1 Flash 1017 Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1017Ultrafast {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1017-ultrafast",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1017_ultrafast,
            display_name: "DeepSeek V4.1 Flash 1017 Ultra-fast",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1017Us {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1017-us",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1017_us,
            display_name: "DeepSeek V4.1 Flash 1017 (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1017UsSpot {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1017-us-spot",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1017_us_spot,
            display_name: "DeepSeek V4.1 Flash 1017 Spot (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1214Flex {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1214-flex",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1214_flex,
            display_name: "DeepSeek V4.1 Flash 1214 Flex",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1214FlexSpot {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1214-flex-spot",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1214_flex_spot,
            display_name: "DeepSeek V4.1 Flash 1214 Flex Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1214Spot {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1214-spot",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1214_spot,
            display_name: "DeepSeek V4.1 Flash 1214 Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1214Ultrafast {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1214-ultrafast",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1214_ultrafast,
            display_name: "DeepSeek V4.1 Flash 1214 Ultra-fast",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1214Us {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1214-us",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1214_us,
            display_name: "DeepSeek V4.1 Flash 1214 (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1Flash1214UsSpot {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-1214-us-spot",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_1214_us_spot,
            display_name: "DeepSeek V4.1 Flash 1214 Spot (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1FlashSpot {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-spot",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_spot,
            display_name: "DeepSeek V4.1 Flash Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1FlashUs {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-us",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_us,
            display_name: "DeepSeek V4.1 Flash (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersDeepseekV4p1FlashUsSpot {
            model_name: "accounts/fireworks/routers/deepseek-v4p1-flash-us-spot",
            constructor_name: accounts_fireworks_routers_deepseek_v4p1_flash_us_spot,
            display_name: "DeepSeek V4.1 Flash Spot (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersEmber1Spot {
            model_name: "accounts/fireworks/routers/ember-1-spot",
            constructor_name: accounts_fireworks_routers_ember_1_spot,
            display_name: "Ember-1 Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersGlm5p3Fast {
            model_name: "accounts/fireworks/routers/glm-5p3-fast",
            constructor_name: accounts_fireworks_routers_glm_5p3_fast,
            display_name: "GLM 5.3 Fast",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersGlm5p3FlashFlex {
            model_name: "accounts/fireworks/routers/glm-5p3-flash-flex",
            constructor_name: accounts_fireworks_routers_glm_5p3_flash_flex,
            display_name: "GLM 5.3 Flash Flex",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksRoutersGlm5p3FlashFlexSpot {
            model_name: "accounts/fireworks/routers/glm-5p3-flash-flex-spot",
            constructor_name: accounts_fireworks_routers_glm_5p3_flash_flex_spot,
            display_name: "GLM 5.3 Flash Flex Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksRoutersGlm5p3FlashSpot {
            model_name: "accounts/fireworks/routers/glm-5p3-flash-spot",
            constructor_name: accounts_fireworks_routers_glm_5p3_flash_spot,
            display_name: "GLM 5.3 Flash Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksRoutersGlm5p3FlashUltrafast {
            model_name: "accounts/fireworks/routers/glm-5p3-flash-ultrafast",
            constructor_name: accounts_fireworks_routers_glm_5p3_flash_ultrafast,
            display_name: "GLM 5.3 Flash Ultra-fast",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksRoutersGlm5p3FlashUs {
            model_name: "accounts/fireworks/routers/glm-5p3-flash-us",
            constructor_name: accounts_fireworks_routers_glm_5p3_flash_us,
            display_name: "GLM 5.3 Flash (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksRoutersGlm5p3FlashUsSpot {
            model_name: "accounts/fireworks/routers/glm-5p3-flash-us-spot",
            constructor_name: accounts_fireworks_routers_glm_5p3_flash_us_spot,
            display_name: "GLM 5.3 Flash Spot (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksRoutersGlm5p3Flex {
            model_name: "accounts/fireworks/routers/glm-5p3-flex",
            constructor_name: accounts_fireworks_routers_glm_5p3_flex,
            display_name: "GLM 5.3 Flex",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersGlm5p3FlexSpot {
            model_name: "accounts/fireworks/routers/glm-5p3-flex-spot",
            constructor_name: accounts_fireworks_routers_glm_5p3_flex_spot,
            display_name: "GLM 5.3 Flex Spot",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersGlm5p3Spot {
            model_name: "accounts/fireworks/routers/glm-5p3-spot",
            constructor_name: accounts_fireworks_routers_glm_5p3_spot,
            display_name: "GLM 5.3 Spot",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersGlm5p3Us {
            model_name: "accounts/fireworks/routers/glm-5p3-us",
            constructor_name: accounts_fireworks_routers_glm_5p3_us,
            display_name: "GLM 5.3 (US)",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersGlm5p3UsSpot {
            model_name: "accounts/fireworks/routers/glm-5p3-us-spot",
            constructor_name: accounts_fireworks_routers_glm_5p3_us_spot,
            display_name: "GLM 5.3 Spot (US)",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersGlm5p4Spot {
            model_name: "accounts/fireworks/routers/glm-5p4-spot",
            constructor_name: accounts_fireworks_routers_glm_5p4_spot,
            display_name: "GLM-5.4 Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersGlmFastLatest {
            model_name: "accounts/fireworks/routers/glm-fast-latest",
            constructor_name: accounts_fireworks_routers_glm_fast_latest,
            display_name: "GLM 5.3 Fast (Latest)",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersGlmFlashLatest {
            model_name: "accounts/fireworks/routers/glm-flash-latest",
            constructor_name: accounts_fireworks_routers_glm_flash_latest,
            display_name: "GLM Flash Latest (GLM 5.3 Flash)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksRoutersGlmLatest {
            model_name: "accounts/fireworks/routers/glm-latest",
            constructor_name: accounts_fireworks_routers_glm_latest,
            display_name: "GLM Latest",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersHy4FlashSpot {
            model_name: "accounts/fireworks/routers/hy4-flash-spot",
            constructor_name: accounts_fireworks_routers_hy4_flash_spot,
            display_name: "Hy4 flash Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersInkling2MiniSpot {
            model_name: "accounts/fireworks/routers/inkling-2-mini-spot",
            constructor_name: accounts_fireworks_routers_inkling_2_mini_spot,
            display_name: "Inkling 2 Mini Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiFastLatest {
            model_name: "accounts/fireworks/routers/kimi-fast-latest",
            constructor_name: accounts_fireworks_routers_kimi_fast_latest,
            display_name: "Kimi Fast Latest",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3Fast {
            model_name: "accounts/fireworks/routers/kimi-k3-fast",
            constructor_name: accounts_fireworks_routers_kimi_k3_fast,
            display_name: "Kimi K3 Fast",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3Spot {
            model_name: "accounts/fireworks/routers/kimi-k3-spot",
            constructor_name: accounts_fireworks_routers_kimi_k3_spot,
            display_name: "Kimi K3 Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3Us {
            model_name: "accounts/fireworks/routers/kimi-k3-us",
            constructor_name: accounts_fireworks_routers_kimi_k3_us,
            display_name: "Kimi K3 (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3UsSpot {
            model_name: "accounts/fireworks/routers/kimi-k3-us-spot",
            constructor_name: accounts_fireworks_routers_kimi_k3_us_spot,
            display_name: "Kimi K3 Spot (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3p1ProFlex {
            model_name: "accounts/fireworks/routers/kimi-k3p1-pro-flex",
            constructor_name: accounts_fireworks_routers_kimi_k3p1_pro_flex,
            display_name: "Kimi K3.1 Pro Flex",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3p1ProSpot {
            model_name: "accounts/fireworks/routers/kimi-k3p1-pro-spot",
            constructor_name: accounts_fireworks_routers_kimi_k3p1_pro_spot,
            display_name: "Kimi K3.1 Pro Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3p1ProUltrafast {
            model_name: "accounts/fireworks/routers/kimi-k3p1-pro-ultrafast",
            constructor_name: accounts_fireworks_routers_kimi_k3p1_pro_ultrafast,
            display_name: "Kimi K3.1 Pro Ultra-fast",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3p1ProUs {
            model_name: "accounts/fireworks/routers/kimi-k3p1-pro-us",
            constructor_name: accounts_fireworks_routers_kimi_k3p1_pro_us,
            display_name: "Kimi K3.1 Pro (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3p1ProUsSpot {
            model_name: "accounts/fireworks/routers/kimi-k3p1-pro-us-spot",
            constructor_name: accounts_fireworks_routers_kimi_k3p1_pro_us_spot,
            display_name: "Kimi K3.1 Pro Spot (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3p2FlashFlex {
            model_name: "accounts/fireworks/routers/kimi-k3p2-flash-flex",
            constructor_name: accounts_fireworks_routers_kimi_k3p2_flash_flex,
            display_name: "Kimi K3.2 Flash Flex",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3p2FlashSpot {
            model_name: "accounts/fireworks/routers/kimi-k3p2-flash-spot",
            constructor_name: accounts_fireworks_routers_kimi_k3p2_flash_spot,
            display_name: "Kimi K3.2 Flash Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiK3p2FlashUs {
            model_name: "accounts/fireworks/routers/kimi-k3p2-flash-us",
            constructor_name: accounts_fireworks_routers_kimi_k3p2_flash_us,
            display_name: "Kimi K3.2 Flash (US)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersKimiLatest {
            model_name: "accounts/fireworks/routers/kimi-latest",
            constructor_name: accounts_fireworks_routers_kimi_latest,
            display_name: "Kimi Latest",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersMinimaxLatest {
            model_name: "accounts/fireworks/routers/minimax-latest",
            constructor_name: accounts_fireworks_routers_minimax_latest,
            display_name: "MiniMax Latest",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksRoutersMinimaxM3p1FlashSpot {
            model_name: "accounts/fireworks/routers/minimax-m3p1-flash-spot",
            constructor_name: accounts_fireworks_routers_minimax_m3p1_flash_spot,
            display_name: "MiniMax-M3.1-Flash Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        AccountsFireworksRoutersMuseSparkOpenSpot {
            model_name: "accounts/fireworks/routers/muse-spark-open-spot",
            constructor_name: accounts_fireworks_routers_muse_spark_open_spot,
            display_name: "Muse Spark Open Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersMuseSparkOpenUltrafast {
            model_name: "accounts/fireworks/routers/muse-spark-open-ultrafast",
            constructor_name: accounts_fireworks_routers_muse_spark_open_ultrafast,
            display_name: "Muse Spark Open Ultra-fast",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersNemotron3UltraNvfp4Spot {
            model_name: "accounts/fireworks/routers/nemotron-3-ultra-nvfp4-spot",
            constructor_name: accounts_fireworks_routers_nemotron_3_ultra_nvfp4_spot,
            display_name: "Nemotron 3 Ultra 550B A55B Spot",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersNemotronLightning3p530bA3bSpot {
            model_name: "accounts/fireworks/routers/nemotron-lightning-3p5-30b-a3b-spot",
            constructor_name: accounts_fireworks_routers_nemotron_lightning_3p5_30b_a3b_spot,
            display_name: "Nemotron 3.5 Lightning 30B A3B Spot",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersQwenMaxLatest {
            model_name: "accounts/fireworks/routers/qwen-max-latest",
            constructor_name: accounts_fireworks_routers_qwen_max_latest,
            display_name: "Qwen Max Latest (Qwen3.8 Max)",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        AccountsFireworksRoutersQwen4MaxSpot {
            model_name: "accounts/fireworks/routers/qwen4-max-spot",
            constructor_name: accounts_fireworks_routers_qwen4_max_spot,
            display_name: "Qwen4 Max Spot",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
    }
}
