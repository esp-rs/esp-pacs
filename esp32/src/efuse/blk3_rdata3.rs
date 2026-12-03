#[doc = "Register `BLK3_RDATA3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLK3_RDATA3` writer"]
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
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn rd_adc1_tp_low(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bits 7:15"]
    #[inline(always)]
    pub fn rd_adc1_tp_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 7) & 0x01ff) as u16)
    }
    #[doc = "Bits 16:22"]
    #[inline(always)]
    pub fn rd_adc2_tp_low(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x7f) as u8)
    }
    #[doc = "Bits 23:31"]
    #[inline(always)]
    pub fn rd_adc2_tp_high(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 23) & 0x01ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:6"]
    #[inline(always)]
    pub fn rd_adc1_tp_low(&mut self) -> crate::FieldWriter<'_, BLK3_RDATA3_SPEC, 7> {
        <crate::FieldWriter<'_, BLK3_RDATA3_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bits 7:15"]
    #[inline(always)]
    pub fn rd_adc1_tp_high(&mut self) -> crate::FieldWriter<'_, BLK3_RDATA3_SPEC, 9, u16> {
        <crate::FieldWriter<'_, BLK3_RDATA3_SPEC, 9, u16>>::new(self, 7)
    }
    #[doc = "Bits 16:22"]
    #[inline(always)]
    pub fn rd_adc2_tp_low(&mut self) -> crate::FieldWriter<'_, BLK3_RDATA3_SPEC, 7> {
        <crate::FieldWriter<'_, BLK3_RDATA3_SPEC, 7>>::new(self, 16)
    }
    #[doc = "Bits 23:31"]
    #[inline(always)]
    pub fn rd_adc2_tp_high(&mut self) -> crate::FieldWriter<'_, BLK3_RDATA3_SPEC, 9, u16> {
        <crate::FieldWriter<'_, BLK3_RDATA3_SPEC, 9, u16>>::new(self, 23)
    }
}
#[doc = "`BLK3_RDATA3` register"]
pub struct BLK3_RDATA3_SPEC;
unsafe impl crate::RegisterSpec for BLK3_RDATA3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
