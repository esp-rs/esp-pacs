#[doc = "Register `SAR_I2C_IO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_I2C_IO` writer"]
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
    #[doc = "Bits 23:27"]
    #[inline(always)]
    pub fn sar_debug_bit_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x1f) as u8)
    }
    #[doc = "Bits 28:29 - Selects a pad the RTC I2C SCL signal connects to. 0: use TOUCH PAD0. 1: use TOUCH PAD2."]
    #[inline(always)]
    pub fn sar_i2c_scl_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - Selects a pad the RTC I2C SDA signal connects to. 0: use TOUCH PAD1. 1: use TOUCH PAD3."]
    #[inline(always)]
    pub fn sar_i2c_sda_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 23:27"]
    #[inline(always)]
    pub fn sar_debug_bit_sel(&mut self) -> crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 5> {
        <crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 5>>::new(self, 23)
    }
    #[doc = "Bits 28:29 - Selects a pad the RTC I2C SCL signal connects to. 0: use TOUCH PAD0. 1: use TOUCH PAD2."]
    #[inline(always)]
    pub fn sar_i2c_scl_sel(&mut self) -> crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - Selects a pad the RTC I2C SDA signal connects to. 0: use TOUCH PAD1. 1: use TOUCH PAD3."]
    #[inline(always)]
    pub fn sar_i2c_sda_sel(&mut self) -> crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 2> {
        <crate::FieldWriter<'_, SAR_I2C_IO_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`SAR_I2C_IO` register"]
pub struct SAR_I2C_IO_SPEC;
unsafe impl crate::RegisterSpec for SAR_I2C_IO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
