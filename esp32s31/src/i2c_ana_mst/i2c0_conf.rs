#[doc = "Register `I2C0_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `I2C0_CONF` writer"]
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
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn i2c0_conf(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x00ff_ffff)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn i2c0_status(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:23"]
    #[inline(always)]
    pub fn i2c0_conf(&mut self) -> crate::FieldWriter<'_, I2C0_CONF_SPEC, 24, u32> {
        <crate::FieldWriter<'_, I2C0_CONF_SPEC, 24, u32>>::new(self, 0)
    }
    #[doc = "Bits 24:31"]
    #[inline(always)]
    pub fn i2c0_status(&mut self) -> crate::FieldWriter<'_, I2C0_CONF_SPEC, 8> {
        <crate::FieldWriter<'_, I2C0_CONF_SPEC, 8>>::new(self, 24)
    }
}
#[doc = "`I2C0_CONF` register"]
pub struct I2C0_CONF_SPEC;
unsafe impl crate::RegisterSpec for I2C0_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
