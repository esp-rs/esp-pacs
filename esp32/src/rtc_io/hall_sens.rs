#[doc = "Register `HALL_SENS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HALL_SENS` writer"]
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
    #[doc = "Bit 30 - Reverse phase of hall sensor"]
    #[inline(always)]
    pub fn hall_phase(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - Power on hall sensor and connect to VP and VN"]
    #[inline(always)]
    pub fn xpd_hall(&self) -> crate::BitReader {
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
    #[doc = "Bit 30 - Reverse phase of hall sensor"]
    #[inline(always)]
    pub fn hall_phase(&mut self) -> crate::BitWriter<'_, HALL_SENS_SPEC> {
        <crate::BitWriter<'_, HALL_SENS_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - Power on hall sensor and connect to VP and VN"]
    #[inline(always)]
    pub fn xpd_hall(&mut self) -> crate::BitWriter<'_, HALL_SENS_SPEC> {
        <crate::BitWriter<'_, HALL_SENS_SPEC>>::new(self, 31)
    }
}
#[doc = "`HALL_SENS` register"]
pub struct HALL_SENS_SPEC;
unsafe impl crate::RegisterSpec for HALL_SENS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
