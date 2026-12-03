#[doc = "Register `TO` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TO` writer"]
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
    #[doc = "Bits 0:4 - Configures the timeout threshold period for SCL stucking at high or low level. The actual period is 2\\^{}(reg_time_out_value).\\\\ Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn time_out_value(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bit 5 - Configures whether to enable timeout control.\\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn time_out_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - Configures the timeout threshold period for SCL stucking at high or low level. The actual period is 2\\^{}(reg_time_out_value).\\\\ Measurement unit: I2C_SCLK \\\\"]
    #[inline(always)]
    pub fn time_out_value(&mut self) -> crate::FieldWriter<'_, TO_SPEC, 5> {
        <crate::FieldWriter<'_, TO_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bit 5 - Configures whether to enable timeout control.\\\\ 0: No effect \\\\ 1: Enable \\\\"]
    #[inline(always)]
    pub fn time_out_en(&mut self) -> crate::BitWriter<'_, TO_SPEC> {
        <crate::BitWriter<'_, TO_SPEC>>::new(self, 5)
    }
}
#[doc = "`TO` register"]
pub struct TO_SPEC;
unsafe impl crate::RegisterSpec for TO_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x10;
}
