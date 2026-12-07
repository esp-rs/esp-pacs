#[doc = "Register `LP_AONCLKRST_HPCPU_RESET_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_HPCPU_RESET_CTRL1` writer"]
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
    #[doc = "Bits 16:23 - HP core0 software stall when set to 8'h86"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_sw_stall_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bits 24:31 - HP core1 software stall when set to 8'h86"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_sw_stall_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 16:23 - HP core0 software stall when set to 8'h86"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore0_sw_stall_code(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL1_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bits 24:31 - HP core1 software stall when set to 8'h86"]
    #[inline(always)]
    pub fn lp_aonclkrst_hpcore1_sw_stall_code(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL1_SPEC, 8> {
        <crate::FieldWriter<'_, LP_AONCLKRST_HPCPU_RESET_CTRL1_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`LP_AONCLKRST_HPCPU_RESET_CTRL1` register"]
pub struct LP_AONCLKRST_HPCPU_RESET_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_HPCPU_RESET_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
