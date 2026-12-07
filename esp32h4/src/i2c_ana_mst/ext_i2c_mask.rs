#[doc = "Register `EXT_I2C_MASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `EXT_I2C_MASK` writer"]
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
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn ext_i2c_sda_i_mask(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn ext_i2c_sda_o_mask(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15"]
    #[inline(always)]
    pub fn ext_i2c_sda_i_mask(&mut self) -> crate::FieldWriter<'_, EXT_I2C_MASK_SPEC, 16, u16> {
        <crate::FieldWriter<'_, EXT_I2C_MASK_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31"]
    #[inline(always)]
    pub fn ext_i2c_sda_o_mask(&mut self) -> crate::FieldWriter<'_, EXT_I2C_MASK_SPEC, 16, u16> {
        <crate::FieldWriter<'_, EXT_I2C_MASK_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`EXT_I2C_MASK` register"]
pub struct EXT_I2C_MASK_SPEC;
unsafe impl crate::RegisterSpec for EXT_I2C_MASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
