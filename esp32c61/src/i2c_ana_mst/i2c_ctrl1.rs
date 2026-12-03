#[doc = "Register `I2C%s_CTRL1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `I2C%s_CTRL1` writer"]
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
    #[doc = "Bits 0:5 - Configures the duration of the high-level period of the SCL driven by I2C0"]
    #[inline(always)]
    pub fn scl_pulse_dur(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:10 - Configures the duration of the low-level period of the SCL driven by I2C0"]
    #[inline(always)]
    pub fn sda_side_guard(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configures the duration of the high-level period of the SCL driven by I2C0"]
    #[inline(always)]
    pub fn scl_pulse_dur(&mut self) -> crate::FieldWriter<'_, I2C_CTRL1_SPEC, 6> {
        <crate::FieldWriter<'_, I2C_CTRL1_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:10 - Configures the duration of the low-level period of the SCL driven by I2C0"]
    #[inline(always)]
    pub fn sda_side_guard(&mut self) -> crate::FieldWriter<'_, I2C_CTRL1_SPEC, 5> {
        <crate::FieldWriter<'_, I2C_CTRL1_SPEC, 5>>::new(self, 6)
    }
}
#[doc = "`I2C%s_CTRL1` register"]
pub struct I2C_CTRL1_SPEC;
unsafe impl crate::RegisterSpec for I2C_CTRL1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x42;
}
