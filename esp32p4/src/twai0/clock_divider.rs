#[doc = "Register `CLOCK_DIVIDER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLOCK_DIVIDER` writer"]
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
    #[doc = "Bits 0:7 - These bits are used to define the frequency at the external CLKOUT pin."]
    #[inline(always)]
    pub fn cd(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - 1: Disable the external CLKOUT pin. 0: Enable the external CLKOUT pin. Software has R/W permission in reset mode and RO in operation mode."]
    #[inline(always)]
    pub fn clock_off(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - These bits are used to define the frequency at the external CLKOUT pin."]
    #[inline(always)]
    pub fn cd(&mut self) -> crate::FieldWriter<'_, CLOCK_DIVIDER_SPEC, 8> {
        <crate::FieldWriter<'_, CLOCK_DIVIDER_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - 1: Disable the external CLKOUT pin. 0: Enable the external CLKOUT pin. Software has R/W permission in reset mode and RO in operation mode."]
    #[inline(always)]
    pub fn clock_off(&mut self) -> crate::BitWriter<'_, CLOCK_DIVIDER_SPEC> {
        <crate::BitWriter<'_, CLOCK_DIVIDER_SPEC>>::new(self, 8)
    }
}
#[doc = "`CLOCK_DIVIDER` register"]
pub struct CLOCK_DIVIDER_SPEC;
unsafe impl crate::RegisterSpec for CLOCK_DIVIDER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
