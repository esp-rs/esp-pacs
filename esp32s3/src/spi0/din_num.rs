#[doc = "Register `DIN_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DIN_NUM` writer"]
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
    #[doc = "Bits 0:1 - SPI_D input delay number."]
    #[inline(always)]
    pub fn din0_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:3 - SPI_Q input delay number."]
    #[inline(always)]
    pub fn din1_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 3) as u8)
    }
    #[doc = "Bits 4:5 - SPI_WP input delay number."]
    #[inline(always)]
    pub fn din2_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - SPI_HD input delay number."]
    #[inline(always)]
    pub fn din3_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - SPI_IO4 input delay number."]
    #[inline(always)]
    pub fn din4_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - SPI_IO5 input delay number."]
    #[inline(always)]
    pub fn din5_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - SPI_IO6 input delay number."]
    #[inline(always)]
    pub fn din6_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - SPI_IO7 input delay number."]
    #[inline(always)]
    pub fn din7_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - SPI_DQS input delay number."]
    #[inline(always)]
    pub fn dins_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - SPI_D input delay number."]
    #[inline(always)]
    pub fn din0_num(&mut self) -> crate::FieldWriter<'_, DIN_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, DIN_NUM_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:3 - SPI_Q input delay number."]
    #[inline(always)]
    pub fn din1_num(&mut self) -> crate::FieldWriter<'_, DIN_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, DIN_NUM_SPEC, 2>>::new(self, 2)
    }
    #[doc = "Bits 4:5 - SPI_WP input delay number."]
    #[inline(always)]
    pub fn din2_num(&mut self) -> crate::FieldWriter<'_, DIN_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, DIN_NUM_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - SPI_HD input delay number."]
    #[inline(always)]
    pub fn din3_num(&mut self) -> crate::FieldWriter<'_, DIN_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, DIN_NUM_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - SPI_IO4 input delay number."]
    #[inline(always)]
    pub fn din4_num(&mut self) -> crate::FieldWriter<'_, DIN_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, DIN_NUM_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - SPI_IO5 input delay number."]
    #[inline(always)]
    pub fn din5_num(&mut self) -> crate::FieldWriter<'_, DIN_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, DIN_NUM_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - SPI_IO6 input delay number."]
    #[inline(always)]
    pub fn din6_num(&mut self) -> crate::FieldWriter<'_, DIN_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, DIN_NUM_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - SPI_IO7 input delay number."]
    #[inline(always)]
    pub fn din7_num(&mut self) -> crate::FieldWriter<'_, DIN_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, DIN_NUM_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - SPI_DQS input delay number."]
    #[inline(always)]
    pub fn dins_num(&mut self) -> crate::FieldWriter<'_, DIN_NUM_SPEC, 2> {
        <crate::FieldWriter<'_, DIN_NUM_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`DIN_NUM` register"]
pub struct DIN_NUM_SPEC;
unsafe impl crate::RegisterSpec for DIN_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
