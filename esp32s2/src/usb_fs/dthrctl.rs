#[doc = "Register `DTHRCTL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DTHRCTL` writer"]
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
    pub fn nonisothren(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn isothren(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bits 2:10"]
    #[inline(always)]
    pub fn txthrlen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 2) & 0x01ff) as u16)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn ahbthrratio(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 3) as u8)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rxthren(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bits 17:25"]
    #[inline(always)]
    pub fn rxthrlen(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 17) & 0x01ff) as u16)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn arbprken(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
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
    pub fn nonisothren(&mut self) -> crate::BitWriter<'_, DTHRCTL_SPEC> {
        <crate::BitWriter<'_, DTHRCTL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn isothren(&mut self) -> crate::BitWriter<'_, DTHRCTL_SPEC> {
        <crate::BitWriter<'_, DTHRCTL_SPEC>>::new(self, 1)
    }
    #[doc = "Bits 2:10"]
    #[inline(always)]
    pub fn txthrlen(&mut self) -> crate::FieldWriter<'_, DTHRCTL_SPEC, 9, u16> {
        <crate::FieldWriter<'_, DTHRCTL_SPEC, 9, u16>>::new(self, 2)
    }
    #[doc = "Bits 11:12"]
    #[inline(always)]
    pub fn ahbthrratio(&mut self) -> crate::FieldWriter<'_, DTHRCTL_SPEC, 2> {
        <crate::FieldWriter<'_, DTHRCTL_SPEC, 2>>::new(self, 11)
    }
    #[doc = "Bit 16"]
    #[inline(always)]
    pub fn rxthren(&mut self) -> crate::BitWriter<'_, DTHRCTL_SPEC> {
        <crate::BitWriter<'_, DTHRCTL_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:25"]
    #[inline(always)]
    pub fn rxthrlen(&mut self) -> crate::FieldWriter<'_, DTHRCTL_SPEC, 9, u16> {
        <crate::FieldWriter<'_, DTHRCTL_SPEC, 9, u16>>::new(self, 17)
    }
    #[doc = "Bit 27"]
    #[inline(always)]
    pub fn arbprken(&mut self) -> crate::BitWriter<'_, DTHRCTL_SPEC> {
        <crate::BitWriter<'_, DTHRCTL_SPEC>>::new(self, 27)
    }
}
#[doc = "`DTHRCTL` register"]
pub struct DTHRCTL_SPEC;
unsafe impl crate::RegisterSpec for DTHRCTL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0802_0020;
}
