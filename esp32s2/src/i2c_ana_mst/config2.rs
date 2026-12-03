#[doc = "Register `CONFIG2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CONFIG2` writer"]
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
    #[doc = "Bits 0:7 - I2C RTC Slave ID"]
    #[inline(always)]
    pub fn slave_id(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bits 8:15 - I2C RTC Address"]
    #[inline(always)]
    pub fn addr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0xff) as u8)
    }
    #[doc = "Bits 16:23 - I2C RTC Data"]
    #[inline(always)]
    pub fn data(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0xff) as u8)
    }
    #[doc = "Bit 18 - I2C RTC SAR Mask"]
    #[inline(always)]
    pub fn sar_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 18) & 1) != 0)
    }
    #[doc = "Bit 22 - I2C RTC BOD Mask"]
    #[inline(always)]
    pub fn bod_mask(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 24 - I2C RTC Write Control"]
    #[inline(always)]
    pub fn wr_cntl(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - I2C RTC Busy"]
    #[inline(always)]
    pub fn busy(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - I2C RTC Slave ID"]
    #[inline(always)]
    pub fn slave_id(&mut self) -> crate::FieldWriter<'_, CONFIG2_SPEC, 8> {
        <crate::FieldWriter<'_, CONFIG2_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bits 8:15 - I2C RTC Address"]
    #[inline(always)]
    pub fn addr(&mut self) -> crate::FieldWriter<'_, CONFIG2_SPEC, 8> {
        <crate::FieldWriter<'_, CONFIG2_SPEC, 8>>::new(self, 8)
    }
    #[doc = "Bits 16:23 - I2C RTC Data"]
    #[inline(always)]
    pub fn data(&mut self) -> crate::FieldWriter<'_, CONFIG2_SPEC, 8> {
        <crate::FieldWriter<'_, CONFIG2_SPEC, 8>>::new(self, 16)
    }
    #[doc = "Bit 18 - I2C RTC SAR Mask"]
    #[inline(always)]
    pub fn sar_mask(&mut self) -> crate::BitWriter<'_, CONFIG2_SPEC> {
        <crate::BitWriter<'_, CONFIG2_SPEC>>::new(self, 18)
    }
    #[doc = "Bit 22 - I2C RTC BOD Mask"]
    #[inline(always)]
    pub fn bod_mask(&mut self) -> crate::BitWriter<'_, CONFIG2_SPEC> {
        <crate::BitWriter<'_, CONFIG2_SPEC>>::new(self, 22)
    }
    #[doc = "Bit 24 - I2C RTC Write Control"]
    #[inline(always)]
    pub fn wr_cntl(&mut self) -> crate::BitWriter<'_, CONFIG2_SPEC> {
        <crate::BitWriter<'_, CONFIG2_SPEC>>::new(self, 24)
    }
}
#[doc = "`CONFIG2` register"]
pub struct CONFIG2_SPEC;
unsafe impl crate::RegisterSpec for CONFIG2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
