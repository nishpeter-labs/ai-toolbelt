//! Brand marks for the Local AI pages: one file per brand in public/local-marks/, painted in the site's ink with a
//! CSS mask so it follows the theme. Logos are trademarks of their owners, used only to identify their products.
//! Brands with no mark show their initials. Where each file came from:
//!   aider.png: aider.chat site icon (Aider-AI/aider)
//!   amazon.svg: Amazon monochrome arrow/a mark
//!   amd.svg: Simple Icons (CC0)
//!   anythingllm.png: Mintplex-Labs/anything-llm anything-llm-icon.png
//!   apple.svg: Lobe Icons (MIT)
//!   asus.svg: Simple Icons (CC0)
//!   baidu.svg: Baidu paw mark (monochrome vector)
//!   beelink.png: bee-link.com header logo (icon only)
//!   chinatelecom.svg: China Telecom mark (monochrome vector)
//!   claudecode.svg: Lobe Icons (MIT)
//!   cline.svg: Lobe Icons (MIT)
//!   codex.svg: Lobe Icons (MIT)
//!   continue.svg: continuedev/continue pluginIcon.svg (mark only)
//!   corsair.svg: Simple Icons (CC0)
//!   deepseek.svg: Lobe Icons (MIT)
//!   dell.svg: Simple Icons (CC0)
//!   exllama.png: turboderp-org/exllamav3 doc/logo.png (cat only)
//!   framework.svg: Simple Icons (CC0)
//!   gigabyte.svg: Wikimedia Commons, Gigabyte Technology Logo.svg (public domain)
//!   gmktec.png: gmktec.com site icon
//!   google.svg: Lobe Icons (MIT)
//!   goose.svg: Lobe Icons (MIT)
//!   hermesagent.svg: Lobe Icons (MIT)
//!   hp.svg: Simple Icons (CC0)
//!   intel.svg: Simple Icons (CC0)
//!   jan.png: jan.ai logo (logo-jan.svg, embedded image)
//!   koboldcpp.png: LostRuins/koboldcpp niko.ico
//!   ktransformers.png: kvcache-ai/ktransformers website logo.png
//!   ling.svg: Lobe Icons (MIT)
//!   llamacpp.svg: ggml-org/llama-brand logo/svg/icon/icon-dark.svg
//!   lmstudio.svg: Lobe Icons (MIT)
//!   localai.svg: mudler/LocalAI website/static/img/brand/mark-color.svg (mark only)
//!   mcp.svg: Lobe Icons (MIT)
//!   meta.svg: Lobe Icons (MIT)
//!   microsoft.svg: Lobe Icons (MIT)
//!   minimax.svg: Lobe Icons (MIT)
//!   minisforum.png: minisforum.com site icon
//!   mistral.svg: Lobe Icons (MIT)
//!   mlx.svg: ml-explore/mlx `docs/logo/mlx_logo.svg`
//!   moonshot.svg: Lobe Icons (MIT)
//!   msi.svg: Simple Icons (CC0)
//!   nanbeige.svg: Nanbeige monogram mark (monochrome vector)
//!   nous.svg: Nous Research emblem (monochrome vector)
//!   nvidia.svg: Lobe Icons (MIT)
//!   ollama.svg: Lobe Icons (MIT)
//!   openai.svg: Lobe Icons (MIT)
//!   openbmb.svg: `OpenBMB` hexagonal mark (monochrome vector)
//!   openclaw.svg: Lobe Icons (MIT)
//!   opencode.svg: Lobe Icons (MIT)
//!   openhands.svg: Lobe Icons (MIT)
//!   openrouter.svg: Lobe Icons (MIT)
//!   openwebui.svg: Lobe Icons (MIT)
//!   poolside.svg: Lobe Icons (MIT)
//!   qwen.svg: Lobe Icons (MIT)
//!   reflection.svg: Lobe Icons (MIT)
//!   roocode.svg: Lobe Icons (MIT)
//!   sarvam.svg: Sarvam AI emblem (monochrome vector)
//!   sber.svg: Sber AI checkmark emblem (monochrome vector)
//!   sglang.png: sgl-project/sglang `assets/logo_square.png`
//!   stepfun.svg: Lobe Icons (MIT)
//!   tencent.svg: Lobe Icons (MIT)
//!   thinkingmachines.svg: thinkingmachines.ai wordmark, set in Chakra Petch Medium (OFL, google/fonts)
//!   unsloth.svg: Lobe Icons (MIT)
//!   vllm.svg: Lobe Icons (MIT)
//!   xiaomi.svg: Simple Icons (CC0)
//!   zai.svg: Lobe Icons (MIT)
pub fn lab_mark(name: &str) -> &'static str {
    match name {
        "Moonshot AI" => "moonshot.svg",
        "Tencent" => "tencent.svg",
        "DeepSeek" => "deepseek.svg",
        "Z.ai" => "zai.svg",
        "Xiaomi" => "xiaomi.svg",
        "inclusionAI" => "ling.svg",
        "MiniMax" => "minimax.svg",
        "Qwen" => "qwen.svg",
        "StepFun" => "stepfun.svg",
        "Mistral AI" => "mistral.svg",
        "Meta" => "meta.svg",
        "Reflection AI" => "reflection.svg",
        "NVIDIA" => "nvidia.svg",
        "OpenAI" => "openai.svg",
        "Google" => "google.svg",
        "Poolside" => "poolside.svg",
        "Thinking Machines" => "thinkingmachines.svg",
        "Amazon" => "amazon.svg",
        "Baidu" => "baidu.svg",
        "Sber AI" => "sber.svg",
        "China Telecom" => "chinatelecom.svg",
        "Sarvam AI" => "sarvam.svg",
        "Nous Research" => "nous.svg",
        "OpenBMB" => "openbmb.svg",
        "Nanbeige" => "nanbeige.svg",
        _ => "",
    }
}
pub fn maker_mark(name: &str) -> &'static str {
    match name {
        "NVIDIA" => "nvidia.svg",
        "AMD" => "amd.svg",
        "Intel" => "intel.svg",
        "Apple" => "apple.svg",
        "Corsair" => "corsair.svg",
        "Framework" => "framework.svg",
        "HP" => "hp.svg",
        "ASUS" => "asus.svg",
        "MSI" => "msi.svg",
        "Dell" => "dell.svg",
        "Microsoft" => "microsoft.svg",
        "GMKtec" => "gmktec.png",
        "Gigabyte" => "gigabyte.svg",
        "Minisforum" => "minisforum.png",
        "Beelink" => "beelink.png",
        _ => "",
    }
}
/// Tools shown with their initials until their maker offers a logo file we can use.
pub const TOOLS_WITHOUT_LOGO: &[&str] = &["botdev"];
pub fn tool_mark(id: &str) -> &'static str {
    match id {
        "llama-cpp" => "llamacpp.svg",
        "ollama" => "ollama.svg",
        "lm-studio" => "lmstudio.svg",
        "mlx-mlx-lm" => "mlx.svg",
        "vllm" => "vllm.svg",
        "sglang" => "sglang.png",
        "exllamav3-tabbyapi" => "exllama.png",
        "ktransformers" => "ktransformers.png",
        "koboldcpp" => "koboldcpp.png",
        "jan" => "jan.png",
        "open-webui" => "openwebui.svg",
        "anythingllm" => "anythingllm.png",
        "localai" => "localai.svg",
        "unsloth" => "unsloth.svg",
        "openclaw" => "openclaw.svg",
        "hermes-agent" => "hermesagent.svg",
        "claude-code" => "claudecode.svg",
        "codex-cli" => "codex.svg",
        "opencode" => "opencode.svg",
        "cline" => "cline.svg",
        "goose" => "goose.svg",
        "openhands" => "openhands.svg",
        "roo-code" => "roocode.svg",
        "continue" => "continue.svg",
        "aider" => "aider.png",
        "mcp" => "mcp.svg",
        _ => "",
    }
}
pub fn cloud_mark(name: &str) -> &'static str {
    match name {
        "OpenRouter" => "openrouter.svg",
        _ => "",
    }
}
/// Wordmarks drawn wider than tall.
pub fn wide(mark: &str) -> bool {
    matches!(
        mark,
        "amd.svg"
            | "asus.svg"
            | "gigabyte.svg"
            | "gmktec.png"
            | "intel.svg"
            | "mlx.svg"
            | "reflection.svg"
            | "thinkingmachines.svg"
    )
}
