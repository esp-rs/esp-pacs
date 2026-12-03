#[doc = "Register `CONFIG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONFIG1` writer"]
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
    #[doc = "Bits 4:16 - I2C RTC Magic Control"]
    #[inline(always)]
    pub fn magic_ctrl(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 4) & 0x1fff) as u16)
    }
    #[doc = "Bits 8:22 - I2C RTC All Mask"]
    #[inline(always)]
    pub fn all_mask(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 8) & 0x7fff) as u16)
    }
    #[doc = "Bit 14 - I2C RTC APLL Mask"]
    #[inline(always)]
    pub fn apll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 17 - I2C RTC BBPLL Mask"]
    #[inline(always)]
    pub fn bbpll(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - I2C RTC SAR Mask"]
    #[inline(always)]
    pub fn sar(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 22 - I2C RTC BOD Mask"]
    #[inline(always)]
    pub fn bod(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 4:16 - I2C RTC Magic Control"]
    #[inline(always)]
    pub fn magic_ctrl(&mut self) -> crate::FieldWriter<'_, CONFIG1_SPEC, 13, u16> {
        <crate::FieldWriter<'_, CONFIG1_SPEC, 13, u16>>::new(self, 4)
    }
    #[doc = "Bits 8:22 - I2C RTC All Mask"]
    #[inline(always)]
    pub fn all_mask(&mut self) -> crate::FieldWriter<'_, CONFIG1_SPEC, 15, u16> {
        <crate::FieldWriter<'_, CONFIG1_SPEC, 15, u16>>::new(self, 8)
    }
    #[doc = "Bit 14 - I2C RTC APLL Mask"]
    #[inline(always)]
    pub fn apll(&mut self) -> crate::BitWriter<'_, CONFIG1_SPEC> {
        <crate::BitWriter<'_, CONFIG1_SPEC>>::new(self, 14)
    }
    #[doc = "Bit 17 - I2C RTC BBPLL Mask"]
    #[inline(always)]
    pub fn bbpll(&mut self) -> crate::BitWriter<'_, CONFIG1_SPEC> {
        <crate::BitWriter<'_, CONFIG1_SPEC>>::new(self, 17)
    }
    #[doc = "Bit 18 - I2C RTC SAR Mask"]
    #[inline(always)]
    pub fn sar(&mut self) -> crate::BitWriter<'_, CONFIG1_SPEC> {
        <crate::BitWriter<'_, CONFIG1_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 22 - I2C RTC BOD Mask"]
    #[inline(always)]
    pub fn bod(&mut self) -> crate::BitWriter<'_, CONFIG1_SPEC> {
        <crate::BitWriter<'_, CONFIG1_SPEC>>::new(self, 22)
    }
}
#[doc = "`CONFIG1` register"]
pub struct CONFIG1_SPEC;
unsafe impl crate::RegisterSpec for CONFIG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
