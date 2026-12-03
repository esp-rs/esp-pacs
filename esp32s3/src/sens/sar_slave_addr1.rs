#[doc = "Register `SAR_SLAVE_ADDR1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SAR_SLAVE_ADDR1` writer"]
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
    #[doc = "Bits 0:10 - configure i2c slave address1"]
    #[inline(always)]
    pub fn sar_i2c_slave_addr1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
    #[doc = "Bits 11:21 - configure i2c slave address0"]
    #[inline(always)]
    pub fn sar_i2c_slave_addr0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 11) & 0x07ff) as u16)
    }
    #[doc = "Bits 22:29 - no public"]
    #[inline(always)]
    pub fn sar_saradc_meas_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10 - configure i2c slave address1"]
    #[inline(always)]
    pub fn sar_i2c_slave_addr1(&mut self) -> crate::FieldWriter<'_, SAR_SLAVE_ADDR1_SPEC, 11, u16> {
        <crate::FieldWriter<'_, SAR_SLAVE_ADDR1_SPEC, 11, u16>>::new(self, 0)
    }
    #[doc = "Bits 11:21 - configure i2c slave address0"]
    #[inline(always)]
    pub fn sar_i2c_slave_addr0(&mut self) -> crate::FieldWriter<'_, SAR_SLAVE_ADDR1_SPEC, 11, u16> {
        <crate::FieldWriter<'_, SAR_SLAVE_ADDR1_SPEC, 11, u16>>::new(self, 11)
    }
}
#[doc = "`SAR_SLAVE_ADDR1` register"]
pub struct SAR_SLAVE_ADDR1_SPEC;
unsafe impl crate::RegisterSpec for SAR_SLAVE_ADDR1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
