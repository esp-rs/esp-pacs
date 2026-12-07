#[doc = "Register `ULP_CP_SLEEP_CYC0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ULP_CP_SLEEP_CYC0` writer"]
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
    #[doc = "Bits 0:31 - sleep cycles for ULP-coprocessor timer"]
    #[inline(always)]
    pub fn sleep_cycles_s0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - sleep cycles for ULP-coprocessor timer"]
    #[inline(always)]
    pub fn sleep_cycles_s0(&mut self) -> crate::FieldWriter<'_, ULP_CP_SLEEP_CYC0_SPEC, 32, u32> {
        <crate::FieldWriter<'_, ULP_CP_SLEEP_CYC0_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`ULP_CP_SLEEP_CYC0` register"]
pub struct ULP_CP_SLEEP_CYC0_SPEC;
unsafe impl crate::RegisterSpec for ULP_CP_SLEEP_CYC0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc8;
}
