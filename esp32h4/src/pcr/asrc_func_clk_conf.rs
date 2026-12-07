#[doc = "Register `ASRC_FUNC_CLK_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ASRC_FUNC_CLK_CONF` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 22 - Set 1 to enable audio_sample rate converter apb clock"]
    #[inline(always)]
    pub fn asrc_apb_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - Set 1 to enable audio_sample rate converter function clock"]
    #[inline(always)]
    pub fn asrc_func_clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - Set 1 to reset audio_sample_rate_converter module"]
    #[inline(always)]
    pub fn asrc_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 22 - Set 1 to enable audio_sample rate converter apb clock"]
    #[inline(always)]
    pub fn asrc_apb_clk_en(&mut self) -> crate::BitWriter<'_, ASRC_FUNC_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ASRC_FUNC_CLK_CONF_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23 - Set 1 to enable audio_sample rate converter function clock"]
    #[inline(always)]
    pub fn asrc_func_clk_en(&mut self) -> crate::BitWriter<'_, ASRC_FUNC_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ASRC_FUNC_CLK_CONF_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 24 - Set 1 to reset audio_sample_rate_converter module"]
    #[inline(always)]
    pub fn asrc_rst_en(&mut self) -> crate::BitWriter<'_, ASRC_FUNC_CLK_CONF_SPEC> {
        <crate::BitWriter<'_, ASRC_FUNC_CLK_CONF_SPEC>>::new(self, 24)
    }
}
#[doc = "`ASRC_FUNC_CLK_CONF` register"]
pub struct ASRC_FUNC_CLK_CONF_SPEC;
unsafe impl crate::RegisterSpec for ASRC_FUNC_CLK_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x00c0_0000;
}
