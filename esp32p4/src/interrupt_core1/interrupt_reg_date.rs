#[doc = "Register `INTERRUPT_REG_DATE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTERRUPT_REG_DATE` writer"]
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
    #[doc = "Bits 0:27 - NA"]
    #[inline(always)]
    pub fn core1_interrupt_reg_date(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:27 - NA"]
    #[inline(always)]
    pub fn core1_interrupt_reg_date(
        &mut self,
    ) -> crate::FieldWriter<'_, INTERRUPT_REG_DATE_SPEC, 28, u32> {
        <crate::FieldWriter<'_, INTERRUPT_REG_DATE_SPEC, 28, u32>>::new(self, 0)
    }
}
#[doc = "`INTERRUPT_REG_DATE` register"]
pub struct INTERRUPT_REG_DATE_SPEC;
unsafe impl crate::RegisterSpec for INTERRUPT_REG_DATE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0250_2280;
}
