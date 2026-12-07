#[doc = "Register `WR_TIM_CONF0_RS_BYPASS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `WR_TIM_CONF0_RS_BYPASS` writer"]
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
    #[doc = "Bit 0 - Configures whether to bypass the Reed-Solomon (RS) correction step.\\\\ 0: Not bypass\\\\ 1: Bypass\\\\"]
    #[inline(always)]
    pub fn bypass_rs_correction(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:11 - Configures which block number to bypass the Reed-Solomon (RS) correction step."]
    #[inline(always)]
    pub fn bypass_rs_blk_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 1) & 0x07ff) as u16)
    }
    #[doc = "Bits 13:20 - Configures the inactive programming time. Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn tpgm_inactive(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 13) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures whether to bypass the Reed-Solomon (RS) correction step.\\\\ 0: Not bypass\\\\ 1: Bypass\\\\"]
    #[inline(always)]
    pub fn bypass_rs_correction(&mut self) -> crate::BitWriter<'_, WR_TIM_CONF0_RS_BYPASS_SPEC> {
        <crate::BitWriter<'_, WR_TIM_CONF0_RS_BYPASS_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 1:11 - Configures which block number to bypass the Reed-Solomon (RS) correction step."]
    #[inline(always)]
    pub fn bypass_rs_blk_num(
        &mut self,
    ) -> crate::FieldWriter<'_, WR_TIM_CONF0_RS_BYPASS_SPEC, 11, u16> {
        <crate::FieldWriter<'_, WR_TIM_CONF0_RS_BYPASS_SPEC, 11, u16>>::new(self, 1)
    }
    #[doc = "Bit 12 - Configures whether to update multi-bit register signals.\\\\ 1: Update\\\\ 0: No effect\\\\"]
    #[inline(always)]
    pub fn update(&mut self) -> crate::BitWriter<'_, WR_TIM_CONF0_RS_BYPASS_SPEC> {
        <crate::BitWriter<'_, WR_TIM_CONF0_RS_BYPASS_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 13:20 - Configures the inactive programming time. Measurement unit: One cycle of the eFuse core clock."]
    #[inline(always)]
    pub fn tpgm_inactive(&mut self) -> crate::FieldWriter<'_, WR_TIM_CONF0_RS_BYPASS_SPEC, 8> {
        <crate::FieldWriter<'_, WR_TIM_CONF0_RS_BYPASS_SPEC, 8>>::new(self, 13)
    }
}
#[doc = "`WR_TIM_CONF0_RS_BYPASS` register"]
pub struct WR_TIM_CONF0_RS_BYPASS_SPEC;
unsafe impl crate::RegisterSpec for WR_TIM_CONF0_RS_BYPASS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2000;
}
