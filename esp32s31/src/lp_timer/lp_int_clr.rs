#[doc = "Register `LP_INT_CLR` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 28 - need_des"]
    #[inline(always)]
    pub fn tick(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn updtae_done(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn main_timer_overflow(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn main_timer(&mut self) -> crate::BitWriter1C<'_, LP_INT_CLR_SPEC> {
        <crate::BitWriter1C<'_, LP_INT_CLR_SPEC>>::new(self, 31)
    }
}
#[doc = "`LP_INT_CLR` register"]
pub struct LP_INT_CLR_SPEC;
unsafe impl crate::RegisterSpec for LP_INT_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0xf000_0000;
}
