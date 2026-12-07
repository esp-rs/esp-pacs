#[doc = "Register `L1_ICACHE1_AUTOLOAD_SCT1_ADDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `L1_ICACHE1_AUTOLOAD_SCT1_ADDR` writer"]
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
    #[doc = "Bits 0:31 - Those bits are used to configure the start virtual address of the second section for autoload operation on L1-ICache1. Note that it should be used together with L1_ICACHE1_AUTOLOAD_SCT1_SIZE and L1_ICACHE_AUTOLOAD_SCT1_ENA."]
    #[inline(always)]
    pub fn l1_icache1_autoload_sct1_addr(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Those bits are used to configure the start virtual address of the second section for autoload operation on L1-ICache1. Note that it should be used together with L1_ICACHE1_AUTOLOAD_SCT1_SIZE and L1_ICACHE_AUTOLOAD_SCT1_ENA."]
    #[inline(always)]
    pub fn l1_icache1_autoload_sct1_addr(
        &mut self,
    ) -> crate::FieldWriter<'_, L1_ICACHE1_AUTOLOAD_SCT1_ADDR_SPEC, 32, u32> {
        <crate::FieldWriter<'_, L1_ICACHE1_AUTOLOAD_SCT1_ADDR_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`L1_ICACHE1_AUTOLOAD_SCT1_ADDR` register"]
pub struct L1_ICACHE1_AUTOLOAD_SCT1_ADDR_SPEC;
unsafe impl crate::RegisterSpec for L1_ICACHE1_AUTOLOAD_SCT1_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
