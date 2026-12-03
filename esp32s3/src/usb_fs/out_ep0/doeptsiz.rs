#[doc = "Register `DOEPTSIZ` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DOEPTSIZ` writer"]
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
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn xfersize(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn pktcnt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bits 29:30"]
    #[inline(always)]
    pub fn supcnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 29) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn xfersize(&mut self) -> crate::FieldWriter<'_, DOEPTSIZ_SPEC, 7, u8, crate::Safe> {
        <crate::FieldWriter<'_, DOEPTSIZ_SPEC, 7, u8, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn pktcnt(&mut self) -> crate::BitWriter<'_, DOEPTSIZ_SPEC> {
        <crate::BitWriter<'_, DOEPTSIZ_SPEC>>::new(self, 19)
    }
    #[doc = "Bits 29:30"]
    #[inline(always)]
    pub fn supcnt(&mut self) -> crate::FieldWriter<'_, DOEPTSIZ_SPEC, 2> {
        <crate::FieldWriter<'_, DOEPTSIZ_SPEC, 2>>::new(self, 29)
    }
}
#[doc = "`DOEPTSIZ` register"]
pub struct DOEPTSIZ_SPEC;
unsafe impl crate::RegisterSpec for DOEPTSIZ_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
