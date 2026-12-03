#[doc = "Register `DOEPINT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DOEPINT` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn xfercompl(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn epdisbld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ahberr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn setup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn outtknepdis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn stsphsercvd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn back2backsetup(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn outpkterr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn bnaintr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pktdrpsts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn bbleerr(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn nakintrpt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn nyepintrpt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn stuppktrcvd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn xfercompl(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn epdisbld(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn ahberr(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn setup(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn outtknepdis(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn stsphsercvd(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn back2backsetup(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn outpkterr(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn bnaintr(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn pktdrpsts(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn bbleerr(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn nakintrpt(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn nyepintrpt(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn stuppktrcvd(&mut self) -> crate::BitWriter<'_, DOEPINT_SPEC> {
        <crate::BitWriter<'_, DOEPINT_SPEC>>::new(self, 15)
    }
}
#[doc = "`DOEPINT` register"]
pub struct DOEPINT_SPEC;
unsafe impl crate::RegisterSpec for DOEPINT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
