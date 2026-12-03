#[doc = "Register `SW_STANDBY_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SW_STANDBY_CFG` writer"]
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
    #[doc = "Bit 0 - Enable standby pin."]
    #[inline(always)]
    pub fn sw_standby_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Clear standby pin."]
    #[inline(always)]
    pub fn sw_standby_clr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Enable standby pin."]
    #[inline(always)]
    pub fn sw_standby_en(&mut self) -> crate::BitWriter<'_, SW_STANDBY_CFG_SPEC> {
        <crate::BitWriter<'_, SW_STANDBY_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Clear standby pin."]
    #[inline(always)]
    pub fn sw_standby_clr(&mut self) -> crate::BitWriter<'_, SW_STANDBY_CFG_SPEC> {
        <crate::BitWriter<'_, SW_STANDBY_CFG_SPEC>>::new(self, 1)
    }
}
#[doc = "`SW_STANDBY_CFG` register"]
pub struct SW_STANDBY_CFG_SPEC;
unsafe impl crate::RegisterSpec for SW_STANDBY_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x02;
}
