#[doc = "Register `HW_I2C_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HW_I2C_CTRL` writer"]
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
    #[doc = "Bits 0:5 - need des"]
    #[inline(always)]
    pub fn hw_i2c_scl_pulse_dur(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bits 6:10 - need des"]
    #[inline(always)]
    pub fn hw_i2c_sda_side_guard(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 0x1f) as u8)
    }
    #[doc = "Bit 11 - need des"]
    #[inline(always)]
    pub fn arbiter_dis(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - need des"]
    #[inline(always)]
    pub fn hw_i2c_scl_pulse_dur(&mut self) -> crate::FieldWriter<'_, HW_I2C_CTRL_SPEC, 6> {
        <crate::FieldWriter<'_, HW_I2C_CTRL_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bits 6:10 - need des"]
    #[inline(always)]
    pub fn hw_i2c_sda_side_guard(&mut self) -> crate::FieldWriter<'_, HW_I2C_CTRL_SPEC, 5> {
        <crate::FieldWriter<'_, HW_I2C_CTRL_SPEC, 5>>::new(self, 6)
    }
    #[doc = "Bit 11 - need des"]
    #[inline(always)]
    pub fn arbiter_dis(&mut self) -> crate::BitWriter<'_, HW_I2C_CTRL_SPEC> {
        <crate::BitWriter<'_, HW_I2C_CTRL_SPEC>>::new(self, 11)
    }
}
#[doc = "`HW_I2C_CTRL` register"]
pub struct HW_I2C_CTRL_SPEC;
unsafe impl crate::RegisterSpec for HW_I2C_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x42;
}
