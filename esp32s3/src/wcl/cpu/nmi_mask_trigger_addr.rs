#[doc = "Register `NMI_MASK_TRIGGER_ADDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `NMI_MASK_TRIGGER_ADDR` writer"]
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
    #[doc = "Bits 0:31 - this field to used to set trigger address, when CPU executes to this address,NMI mask automatically fails"]
    #[inline(always)]
    pub fn nmi_mask_trigger_addr(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - this field to used to set trigger address, when CPU executes to this address,NMI mask automatically fails"]
    #[inline(always)]
    pub fn nmi_mask_trigger_addr(
        &mut self,
    ) -> crate::FieldWriter<'_, NMI_MASK_TRIGGER_ADDR_SPEC, 32, u32> {
        <crate::FieldWriter<'_, NMI_MASK_TRIGGER_ADDR_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`NMI_MASK_TRIGGER_ADDR` register"]
pub struct NMI_MASK_TRIGGER_ADDR_SPEC;
unsafe impl crate::RegisterSpec for NMI_MASK_TRIGGER_ADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
