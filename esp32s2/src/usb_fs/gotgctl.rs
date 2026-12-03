#[doc = "Register `GOTGCTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GOTGCTL` writer"]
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
    pub fn sesreqscs(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sesreq(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn vbvalidoven(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn vbvalidovval(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn avalidoven(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn avalidovval(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn bvalidoven(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn bvalidovval(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn hstnegscs(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn hnpreq(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn hstsethnpen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn devhnpen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn ehen(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn dbncefltrbypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn conidsts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn dbnctime(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn asesvld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn bsesvld(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn otgver(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn curmod(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn sesreq(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn vbvalidoven(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn vbvalidovval(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn avalidoven(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn avalidovval(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn bvalidoven(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn bvalidovval(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn hnpreq(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn hstsethnpen(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn devhnpen(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn ehen(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn dbncefltrbypass(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn otgver(&mut self) -> crate::BitWriter<'_, GOTGCTL_SPEC> {
        <crate::BitWriter<'_, GOTGCTL_SPEC>>::new(self, 20)
    }
}
#[doc = "`GOTGCTL` register"]
pub struct GOTGCTL_SPEC;
unsafe impl crate::RegisterSpec for GOTGCTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
