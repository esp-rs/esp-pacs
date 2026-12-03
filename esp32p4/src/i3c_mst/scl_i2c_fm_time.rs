#[doc = "Register `SCL_I2C_FM_TIME` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_I2C_FM_TIME` writer"]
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
    #[doc = "Bits 0:15 - NA"]
    #[inline(always)]
    pub fn reg_i2c_fm_low_period(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - The SCL open-drain low count timing for I2C Fast Mode transfers."]
    #[inline(always)]
    pub fn reg_i2c_fm_high_period(&self) -> crate::FieldReader<u16> {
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
    #[doc = "Bits 0:15 - NA"]
    #[inline(always)]
    pub fn reg_i2c_fm_low_period(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_I2C_FM_TIME_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SCL_I2C_FM_TIME_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - The SCL open-drain low count timing for I2C Fast Mode transfers."]
    #[inline(always)]
    pub fn reg_i2c_fm_high_period(
        &mut self,
    ) -> crate::FieldWriter<'_, SCL_I2C_FM_TIME_SPEC, 16, u16> {
        <crate::FieldWriter<'_, SCL_I2C_FM_TIME_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`SCL_I2C_FM_TIME` register"]
pub struct SCL_I2C_FM_TIME_SPEC;
unsafe impl crate::RegisterSpec for SCL_I2C_FM_TIME_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x004b_00a3;
}
