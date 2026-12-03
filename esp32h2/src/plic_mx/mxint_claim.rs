#[doc = "Register `MXINT_CLAIM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MXINT_CLAIM` writer"]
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
    #[doc = "Bits 0:31 - hp_mb_int is generated after writing 32'h20200721 to core0_lp_intr_flag."]
    #[inline(always)]
    pub fn cpu_mxint_claim(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - hp_mb_int is generated after writing 32'h20200721 to core0_lp_intr_flag."]
    #[inline(always)]
    pub fn cpu_mxint_claim(&mut self) -> crate::FieldWriter<'_, MXINT_CLAIM_SPEC, 32, u32> {
        <crate::FieldWriter<'_, MXINT_CLAIM_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`MXINT_CLAIM` register"]
pub struct MXINT_CLAIM_SPEC;
unsafe impl crate::RegisterSpec for MXINT_CLAIM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
