#[doc = "Register `HP_ACTIVE_XTAL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_ACTIVE_XTAL` writer"]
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
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_xtalx2(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_xtal(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_xtalx2(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_XTAL_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_XTAL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hp_active_xpd_xtal(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_XTAL_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_XTAL_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_ACTIVE_XTAL` register"]
pub struct HP_ACTIVE_XTAL_SPEC;
unsafe impl crate::RegisterSpec for HP_ACTIVE_XTAL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc000_0000;
}
