#[doc = "Register `GINTSTS` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GINTSTS` writer"]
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
    pub fn curmod_int(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn modemis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn otgint(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn sof(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn rxflvi(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn nptxfemp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn ginnakeff(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn goutnakeff(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn erlysusp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn usbsusp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn usbrst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn enumdone(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn isooutdrop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn eopf(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn epmis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18"]
    #[inline(always)]
    pub fn iepint(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 19"]
    #[inline(always)]
    pub fn oepint(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 19) & 1) != 0)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn incompisoin(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn incompip(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn fetsusp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn resetdet(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24"]
    #[inline(always)]
    pub fn prtlnt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25"]
    #[inline(always)]
    pub fn hchlnt(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn ptxfemp(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn conidstschng(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn disconnint(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn sessreqint(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn wkupint(&self) -> crate::BitReader {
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
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn modemis(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn sof(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 10"]
    #[inline(always)]
    pub fn erlysusp(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11"]
    #[inline(always)]
    pub fn usbsusp(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn usbrst(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13"]
    #[inline(always)]
    pub fn enumdone(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 13)
    }
    #[doc = "Bit 14"]
    #[inline(always)]
    pub fn isooutdrop(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn eopf(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 15)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn epmis(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 20"]
    #[inline(always)]
    pub fn incompisoin(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn incompip(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 21)
    }
    #[doc = "Bit 22"]
    #[inline(always)]
    pub fn fetsusp(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 23"]
    #[inline(always)]
    pub fn resetdet(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 23)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn conidstschng(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn disconnint(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn sessreqint(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn wkupint(&mut self) -> crate::BitWriter1C<'_, GINTSTS_SPEC> {
        <crate::BitWriter1C<'_, GINTSTS_SPEC>>::new(self, 31)
    }
}
#[doc = "`GINTSTS` register"]
pub struct GINTSTS_SPEC;
unsafe impl crate::RegisterSpec for GINTSTS_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const ONE_TO_MODIFY_FIELDS_BITMAP: u32 = 0xf0f2_fc0a;
}
