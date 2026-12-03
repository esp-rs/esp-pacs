#[doc = "Register `SRAM_CTRL_2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SRAM_CTRL_2` writer"]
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
    #[doc = "Bits 0:21 - This field is used to power up internal SRAM."]
    #[inline(always)]
    pub fn sram_force_pu(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x003f_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:21 - This field is used to power up internal SRAM."]
    #[inline(always)]
    pub fn sram_force_pu(&mut self) -> crate::FieldWriter<'_, SRAM_CTRL_2_SPEC, 22, u32> {
        <crate::FieldWriter<'_, SRAM_CTRL_2_SPEC, 22, u32>>::new(self, 0)
    }
}
#[doc = "`SRAM_CTRL_2` register"]
pub struct SRAM_CTRL_2_SPEC;
unsafe impl crate::RegisterSpec for SRAM_CTRL_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x003f_ffff;
}
