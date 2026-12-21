#[doc = "Register `HT_SIG%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HT_SIG%s` writer"]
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
    #[doc = "Bits 0:2 - MCS index"]
    #[inline(always)]
    pub fn mcs(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bit 31 - Short guard interval"]
    #[inline(always)]
    pub fn short_gi(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:2 - MCS index"]
    #[inline(always)]
    pub fn mcs(&mut self) -> crate::FieldWriter<'_, HT_SIG_SPEC, 3> {
        <crate::FieldWriter<'_, HT_SIG_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bit 31 - Short guard interval"]
    #[inline(always)]
    pub fn short_gi(&mut self) -> crate::BitWriter<'_, HT_SIG_SPEC> {
        <crate::BitWriter<'_, HT_SIG_SPEC>>::new(self, 31)
    }
}
#[doc = "`HT_SIG%s` register"]
pub struct HT_SIG_SPEC;
unsafe impl crate::RegisterSpec for HT_SIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
