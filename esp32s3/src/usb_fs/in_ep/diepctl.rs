#[doc = "Register `DIEPCTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DIEPCTL` writer"]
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
    #[doc = "Bits 0:10"]
    #[inline(always)]
    pub fn mps(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn usbactep(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 17"]
    #[inline(always)]
    pub fn naksts(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn eptype(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn stall(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bits 22:25"]
    #[inline(always)]
    pub fn txfnum(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0x0f) as u8)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn epdis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn epena(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:10"]
    #[inline(always)]
    pub fn mps(&mut self) -> crate::FieldWriter<'_, DIEPCTL_SPEC, 11, u16, crate::Safe> {
        <crate::FieldWriter<'_, DIEPCTL_SPEC, 11, u16, crate::Safe>>::new(self, 0)
    }
    #[doc = "Bit 15"]
    #[inline(always)]
    pub fn usbactep(&mut self) -> crate::BitWriter<'_, DIEPCTL_SPEC> {
        <crate::BitWriter<'_, DIEPCTL_SPEC>>::new(self, 15)
    }
    #[doc = "Bits 18:19"]
    #[inline(always)]
    pub fn eptype(&mut self) -> crate::FieldWriter<'_, DIEPCTL_SPEC, 2, u8, crate::Safe> {
        <crate::FieldWriter<'_, DIEPCTL_SPEC, 2, u8, crate::Safe>>::new(self, 18)
    }
    #[doc = "Bit 21"]
    #[inline(always)]
    pub fn stall(&mut self) -> crate::BitWriter<'_, DIEPCTL_SPEC> {
        <crate::BitWriter<'_, DIEPCTL_SPEC>>::new(self, 21)
    }
    #[doc = "Bits 22:25"]
    #[inline(always)]
    pub fn txfnum(&mut self) -> crate::FieldWriter<'_, DIEPCTL_SPEC, 4> {
        <crate::FieldWriter<'_, DIEPCTL_SPEC, 4>>::new(self, 22)
    }
    #[doc = "Bit 26"]
    #[inline(always)]
    pub fn cnak(&mut self) -> crate::BitWriter<'_, DIEPCTL_SPEC> {
        <crate::BitWriter<'_, DIEPCTL_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn snak(&mut self) -> crate::BitWriter<'_, DIEPCTL_SPEC> {
        <crate::BitWriter<'_, DIEPCTL_SPEC>>::new(self, 27)
    }
    #[doc = "Bit 28"]
    #[inline(always)]
    pub fn setd0pid(&mut self) -> crate::BitWriter<'_, DIEPCTL_SPEC> {
        <crate::BitWriter<'_, DIEPCTL_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29"]
    #[inline(always)]
    pub fn setd1pid(&mut self) -> crate::BitWriter<'_, DIEPCTL_SPEC> {
        <crate::BitWriter<'_, DIEPCTL_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn epdis(&mut self) -> crate::BitWriter<'_, DIEPCTL_SPEC> {
        <crate::BitWriter<'_, DIEPCTL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn epena(&mut self) -> crate::BitWriter<'_, DIEPCTL_SPEC> {
        <crate::BitWriter<'_, DIEPCTL_SPEC>>::new(self, 31)
    }
}
#[doc = "`DIEPCTL` register"]
pub struct DIEPCTL_SPEC;
unsafe impl crate::RegisterSpec for DIEPCTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x8000;
}
