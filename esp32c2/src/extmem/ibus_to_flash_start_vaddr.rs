#[doc = "Register `IBUS_TO_FLASH_START_VADDR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IBUS_TO_FLASH_START_VADDR` writer"]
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
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address of ibus to access flash. The register is used to give constraints to ibus access counter."]
    #[inline(always)]
    pub fn ibus_to_flash_start_vaddr(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - The bits are used to configure the start virtual address of ibus to access flash. The register is used to give constraints to ibus access counter."]
    #[inline(always)]
    pub fn ibus_to_flash_start_vaddr(
        &mut self,
    ) -> crate::FieldWriter<'_, IBUS_TO_FLASH_START_VADDR_SPEC, 32, u32> {
        <crate::FieldWriter<'_, IBUS_TO_FLASH_START_VADDR_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`IBUS_TO_FLASH_START_VADDR` register"]
pub struct IBUS_TO_FLASH_START_VADDR_SPEC;
unsafe impl crate::RegisterSpec for IBUS_TO_FLASH_START_VADDR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x4200_0000;
}
