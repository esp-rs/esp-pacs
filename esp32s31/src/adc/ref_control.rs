#[doc = "Register `REF_CONTROL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `REF_CONTROL` writer"]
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
    #[doc = "Bit 29 - control the refgen short vdd"]
    #[inline(always)]
    pub fn rtc_ref_delay(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - control the refgen module pre charge"]
    #[inline(always)]
    pub fn rtc_pre_charge(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - control the refgen module power up"]
    #[inline(always)]
    pub fn rtc_xpd_refgen(&self) -> crate::BitReader {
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
    #[doc = "Bit 29 - control the refgen short vdd"]
    #[inline(always)]
    pub fn rtc_ref_delay(&mut self) -> crate::BitWriter<'_, REF_CONTROL_SPEC> {
        <crate::BitWriter<'_, REF_CONTROL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - control the refgen module pre charge"]
    #[inline(always)]
    pub fn rtc_pre_charge(&mut self) -> crate::BitWriter<'_, REF_CONTROL_SPEC> {
        <crate::BitWriter<'_, REF_CONTROL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - control the refgen module power up"]
    #[inline(always)]
    pub fn rtc_xpd_refgen(&mut self) -> crate::BitWriter<'_, REF_CONTROL_SPEC> {
        <crate::BitWriter<'_, REF_CONTROL_SPEC>>::new(self, 31)
    }
}
#[doc = "`REF_CONTROL` register"]
pub struct REF_CONTROL_SPEC;
unsafe impl crate::RegisterSpec for REF_CONTROL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
