#[doc = "Register `LP_CLK_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_CLK_CTRL` writer"]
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
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn clk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 14 - reserved"]
    #[inline(always)]
    pub fn lp_fosc_hp_cken(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - need_des"]
    #[inline(always)]
    pub fn clk_en(&mut self) -> crate::BitWriter<'_, LP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 14 - reserved"]
    #[inline(always)]
    pub fn lp_fosc_hp_cken(&mut self) -> crate::BitWriter<'_, LP_CLK_CTRL_SPEC> {
        <crate::BitWriter<'_, LP_CLK_CTRL_SPEC>>::new(self, 14)
    }
}
#[doc = "`LP_CLK_CTRL` register"]
pub struct LP_CLK_CTRL_SPEC;
unsafe impl crate::RegisterSpec for LP_CLK_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4001;
}
