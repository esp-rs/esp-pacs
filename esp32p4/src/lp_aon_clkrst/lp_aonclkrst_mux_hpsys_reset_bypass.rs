#[doc = "Register `LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS` writer"]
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
    #[doc = "Bits 0:31 - reserved"]
    #[inline(always)]
    pub fn lp_aonclkrst_mux_hpsys_reset_bypass(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - reserved"]
    #[inline(always)]
    pub fn lp_aonclkrst_mux_hpsys_reset_bypass(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS_SPEC, 32, u32> {
        <crate::FieldWriter<'_, LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS` register"]
pub struct LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_MUX_HPSYS_RESET_BYPASS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
