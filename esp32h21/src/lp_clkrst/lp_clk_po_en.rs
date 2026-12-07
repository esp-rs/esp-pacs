#[doc = "Register `LP_CLK_PO_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_CLK_PO_EN` writer"]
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
    pub fn aon_slow_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn aon_fast_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn sosc_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn fosc_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn osc32k_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn xtal32k_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn core_efuse_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn slow_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn fast_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn rng_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn lpbus_oen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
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
    pub fn aon_slow_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - need_des"]
    #[inline(always)]
    pub fn aon_fast_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - need_des"]
    #[inline(always)]
    pub fn sosc_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - need_des"]
    #[inline(always)]
    pub fn fosc_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4 - need_des"]
    #[inline(always)]
    pub fn osc32k_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - need_des"]
    #[inline(always)]
    pub fn xtal32k_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6 - need_des"]
    #[inline(always)]
    pub fn core_efuse_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - need_des"]
    #[inline(always)]
    pub fn slow_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn fast_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9 - need_des"]
    #[inline(always)]
    pub fn rng_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn lpbus_oen(&mut self) -> crate::BitWriter<'_, LP_CLK_PO_EN_SPEC> {
        <crate::BitWriter<'_, LP_CLK_PO_EN_SPEC>>::new(self, 10)
    }
}
#[doc = "`LP_CLK_PO_EN` register"]
pub struct LP_CLK_PO_EN_SPEC;
unsafe impl crate::RegisterSpec for LP_CLK_PO_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07ff;
}
