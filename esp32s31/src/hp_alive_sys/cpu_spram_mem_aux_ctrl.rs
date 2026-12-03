#[doc = "Register `CPU_SPRAM_MEM_AUX_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CPU_SPRAM_MEM_AUX_CTRL` writer"]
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
    #[doc = "Bits 0:31 - spram mem aux ctrl , control CPU power domain"]
    #[inline(always)]
    pub fn cpu_spram_mem_aux_ctrl(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - spram mem aux ctrl , control CPU power domain"]
    #[inline(always)]
    pub fn cpu_spram_mem_aux_ctrl(
        &mut self,
    ) -> crate::FieldWriter<'_, CPU_SPRAM_MEM_AUX_CTRL_SPEC, 32, u32> {
        <crate::FieldWriter<'_, CPU_SPRAM_MEM_AUX_CTRL_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`CPU_SPRAM_MEM_AUX_CTRL` register"]
pub struct CPU_SPRAM_MEM_AUX_CTRL_SPEC;
unsafe impl crate::RegisterSpec for CPU_SPRAM_MEM_AUX_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x2070;
}
