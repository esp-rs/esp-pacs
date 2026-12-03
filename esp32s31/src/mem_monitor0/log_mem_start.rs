#[doc = "Register `LOG_MEM_START` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LOG_MEM_START` writer"]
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
    #[doc = "Bits 0:31 - Configures the starting address of the storage space for recorded data."]
    #[inline(always)]
    pub fn log_mem_start(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Configures the starting address of the storage space for recorded data."]
    #[inline(always)]
    pub fn log_mem_start(&mut self) -> crate::FieldWriter<'_, LOG_MEM_START_SPEC, 32, u32> {
        <crate::FieldWriter<'_, LOG_MEM_START_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`LOG_MEM_START` register"]
pub struct LOG_MEM_START_SPEC;
unsafe impl crate::RegisterSpec for LOG_MEM_START_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
