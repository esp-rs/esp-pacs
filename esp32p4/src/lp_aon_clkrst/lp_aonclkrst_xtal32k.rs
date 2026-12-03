#[doc = "Register `LP_AONCLKRST_XTAL32K` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_AONCLKRST_XTAL32K` writer"]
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
    #[doc = "Bits 22:24 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_dres_xtal32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bits 25:27 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_dgm_xtal32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 7) as u8)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_dbuf_xtal32k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bits 29:31 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_dac_xtal32k(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 22:24 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_dres_xtal32k(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_XTAL32K_SPEC, 3> {
        <crate::FieldWriter<'_, LP_AONCLKRST_XTAL32K_SPEC, 3>>::new(self, 22)
    }
    #[doc = "Bits 25:27 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_dgm_xtal32k(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_XTAL32K_SPEC, 3> {
        <crate::FieldWriter<'_, LP_AONCLKRST_XTAL32K_SPEC, 3>>::new(self, 25)
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_dbuf_xtal32k(&mut self) -> crate::BitWriter<'_, LP_AONCLKRST_XTAL32K_SPEC> {
        <crate::BitWriter<'_, LP_AONCLKRST_XTAL32K_SPEC>>::new(self, 28)
    }
    #[doc = "Bits 29:31 - need_des"]
    #[inline(always)]
    pub fn lp_aonclkrst_dac_xtal32k(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_AONCLKRST_XTAL32K_SPEC, 3> {
        <crate::FieldWriter<'_, LP_AONCLKRST_XTAL32K_SPEC, 3>>::new(self, 29)
    }
}
#[doc = "`LP_AONCLKRST_XTAL32K` register"]
pub struct LP_AONCLKRST_XTAL32K_SPEC;
unsafe impl crate::RegisterSpec for LP_AONCLKRST_XTAL32K_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x66c0_0000;
}
