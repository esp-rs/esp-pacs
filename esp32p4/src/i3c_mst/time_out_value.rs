#[doc = "Register `TIME_OUT_VALUE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TIME_OUT_VALUE` writer"]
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
    #[doc = "Bits 0:4 - NA"]
    #[inline(always)]
    pub fn reg_resp_buf_to_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_resp_buf_to_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bits 6:10 - NA"]
    #[inline(always)]
    pub fn reg_ibi_data_buf_to_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x1f) as u8)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn reg_ibi_data_buf_to_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bits 12:16 - NA"]
    #[inline(always)]
    pub fn reg_ibi_status_buf_to_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x1f) as u8)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn reg_ibi_status_buf_to_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 18:22 - NA"]
    #[inline(always)]
    pub fn reg_rx_data_buf_to_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x1f) as u8)
    }
    #[doc = "Bit 23 - NA"]
    #[inline(always)]
    pub fn reg_rx_data_buf_to_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 23) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - NA"]
    #[inline(always)]
    pub fn reg_resp_buf_to_value(&mut self) -> crate::FieldWriter<'_, TIME_OUT_VALUE_SPEC, 5> {
        <crate::FieldWriter<'_, TIME_OUT_VALUE_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bit 5 - NA"]
    #[inline(always)]
    pub fn reg_resp_buf_to_en(&mut self) -> crate::BitWriter<'_, TIME_OUT_VALUE_SPEC> {
        <crate::BitWriter<'_, TIME_OUT_VALUE_SPEC>>::new(self, 5)
    }
    #[doc = "Bits 6:10 - NA"]
    #[inline(always)]
    pub fn reg_ibi_data_buf_to_value(&mut self) -> crate::FieldWriter<'_, TIME_OUT_VALUE_SPEC, 5> {
        <crate::FieldWriter<'_, TIME_OUT_VALUE_SPEC, 5>>::new(self, 6)
    }
    #[doc = "Bit 11 - NA"]
    #[inline(always)]
    pub fn reg_ibi_data_buf_to_en(&mut self) -> crate::BitWriter<'_, TIME_OUT_VALUE_SPEC> {
        <crate::BitWriter<'_, TIME_OUT_VALUE_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 12:16 - NA"]
    #[inline(always)]
    pub fn reg_ibi_status_buf_to_value(
        &mut self,
    ) -> crate::FieldWriter<'_, TIME_OUT_VALUE_SPEC, 5> {
        <crate::FieldWriter<'_, TIME_OUT_VALUE_SPEC, 5>>::new(self, 12)
    }
    #[doc = "Bit 17 - NA"]
    #[inline(always)]
    pub fn reg_ibi_status_buf_to_en(&mut self) -> crate::BitWriter<'_, TIME_OUT_VALUE_SPEC> {
        <crate::BitWriter<'_, TIME_OUT_VALUE_SPEC>>::new(self, 17)
    }
    #[doc = "Bits 18:22 - NA"]
    #[inline(always)]
    pub fn reg_rx_data_buf_to_value(&mut self) -> crate::FieldWriter<'_, TIME_OUT_VALUE_SPEC, 5> {
        <crate::FieldWriter<'_, TIME_OUT_VALUE_SPEC, 5>>::new(self, 18)
    }
    #[doc = "Bit 23 - NA"]
    #[inline(always)]
    pub fn reg_rx_data_buf_to_en(&mut self) -> crate::BitWriter<'_, TIME_OUT_VALUE_SPEC> {
        <crate::BitWriter<'_, TIME_OUT_VALUE_SPEC>>::new(self, 23)
    }
}
#[doc = "`TIME_OUT_VALUE` register"]
pub struct TIME_OUT_VALUE_SPEC;
unsafe impl crate::RegisterSpec for TIME_OUT_VALUE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0041_0410;
}
