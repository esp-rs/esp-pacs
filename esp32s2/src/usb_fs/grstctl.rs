#[doc = "Register `GRSTCTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GRSTCTL` writer"]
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
    pub fn csftrst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn piufssftrst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn frmcntrrst(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn rxfflsh(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn txfflsh(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:10"]
    #[inline(always)]
    pub fn txfnum(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x1f) as u8)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn dmareq(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn ahbidle(&self) -> crate::BitReader {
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn csftrst(&mut self) -> crate::BitWriter<'_, GRSTCTL_SPEC> {
        <crate::BitWriter<'_, GRSTCTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn piufssftrst(&mut self) -> crate::BitWriter<'_, GRSTCTL_SPEC> {
        <crate::BitWriter<'_, GRSTCTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn frmcntrrst(&mut self) -> crate::BitWriter<'_, GRSTCTL_SPEC> {
        <crate::BitWriter<'_, GRSTCTL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn rxfflsh(&mut self) -> crate::BitWriter<'_, GRSTCTL_SPEC> {
        <crate::BitWriter<'_, GRSTCTL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn txfflsh(&mut self) -> crate::BitWriter<'_, GRSTCTL_SPEC> {
        <crate::BitWriter<'_, GRSTCTL_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:10"]
    #[inline(always)]
    pub fn txfnum(&mut self) -> crate::FieldWriter<'_, GRSTCTL_SPEC, 5> {
        <crate::FieldWriter<'_, GRSTCTL_SPEC, 5>>::new(self, 6)
    }
}
#[doc = "`GRSTCTL` register"]
pub struct GRSTCTL_SPEC;
unsafe impl crate::RegisterSpec for GRSTCTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
