//! Capabilities for stepfun models.
//!
//! This module defines model types and their capabilities for stepfun providers.
//! Users can implement additional traits on custom models.

use crate::core::capabilities::*;
use crate::model_capabilities;
use crate::providers::stepfun::Stepfun;

model_capabilities! {
    provider: Stepfun,
    models: {
        DeepseekV41Flash {
            model_name: "deepseek-v4.1-flash",
            constructor_name: deepseek_v4_1_flash,
            display_name: "DeepSeek V4.1 Flash",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        Step132k {
            model_name: "step-1-32k",
            constructor_name: step_1_32k,
            display_name: "Step 1 (32K)",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        Step1oTurboVision {
            model_name: "step-1o-turbo-vision",
            constructor_name: step_1o_turbo_vision,
            display_name: "Step-1o Turbo Vision",
            capabilities: [ImageInputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        Step216k {
            model_name: "step-2-16k",
            constructor_name: step_2_16k,
            display_name: "Step 2 (16K)",
            capabilities: [ReasoningSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        Step35Flash {
            model_name: "step-3.5-flash",
            constructor_name: step_3_5_flash,
            display_name: "Step 3.5 Flash",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        Step35Flash2603 {
            model_name: "step-3.5-flash-2603",
            constructor_name: step_3_5_flash_2603,
            display_name: "Step 3.5 Flash 2603",
            capabilities: [ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
        Step37Flash {
            model_name: "step-3.7-flash",
            constructor_name: step_3_7_flash,
            display_name: "Step 3.7 Flash",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        Step5 {
            model_name: "step-5",
            constructor_name: step_5,
            display_name: "Step 5",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        Step5Preview {
            model_name: "step-5-preview",
            constructor_name: step_5_preview,
            display_name: "Step 5 Preview",
            capabilities: [ImageInputSupport, ReasoningSupport, StructuredOutputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport, VideoInputSupport]
        },
        StepTts2 {
            model_name: "step-tts-2",
            constructor_name: step_tts_2,
            display_name: "Step TTS 2",
            capabilities: [AudioOutputSupport, TextInputSupport]
        },
        Stepaudio25Asr {
            model_name: "stepaudio-2.5-asr",
            constructor_name: stepaudio_2_5_asr,
            display_name: "StepAudio 2.5 ASR",
            capabilities: [AudioInputSupport, ImageInputSupport, TextOutputSupport]
        },
        Stepaudio25Chat {
            model_name: "stepaudio-2.5-chat",
            constructor_name: stepaudio_2_5_chat,
            display_name: "StepAudio 2.5 Chat",
            capabilities: [AudioInputSupport, ImageInputSupport, TextInputSupport, TextOutputSupport]
        },
        Stepaudio25Tts {
            model_name: "stepaudio-2.5-tts",
            constructor_name: stepaudio_2_5_tts,
            display_name: "StepAudio 2.5 TTS",
            capabilities: [AudioOutputSupport, TextInputSupport]
        },
        Stepaudio3Chat {
            model_name: "stepaudio-3-chat",
            constructor_name: stepaudio_3_chat,
            display_name: "StepAudio 3 Chat",
            capabilities: [AudioInputSupport, ImageInputSupport, TextInputSupport, TextOutputSupport, ToolCallSupport]
        },
    }
}
