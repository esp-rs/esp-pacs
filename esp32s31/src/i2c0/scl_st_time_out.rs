#[doc = "Register `SCL_ST_TIME_OUT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SCL_ST_TIME_OUT` writer"]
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
    #[doc = "Bits 0:4 - Configures the threshold value of SCL_FSM state unchanged period. It should be no more than 23, more than 1.\\\\ \\[ \\text{Threshold} = 2^{\\text{I2C_SCL_ST_TO_I2C} - 1} \\] Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn scl_st_to(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - Configures the threshold value of SCL_FSM state unchanged period. It should be no more than 23, more than 1.\\\\ \\[ \\text{Threshold} = 2^{\\text{I2C_SCL_ST_TO_I2C} - 1} \\] Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn scl_st_to(&mut self) -> crate::FieldWriter<'_, SCL_ST_TIME_OUT_SPEC, 5> {
        <crate::FieldWriter<'_, SCL_ST_TIME_OUT_SPEC, 5>>::new(self, 0)
    }
}
#[doc = "`SCL_ST_TIME_OUT` register"]
pub struct SCL_ST_TIME_OUT_SPEC;
unsafe impl crate::RegisterSpec for SCL_ST_TIME_OUT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x10;
}
