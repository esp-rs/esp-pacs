#[doc = "Register `BACKUP_DMA_CFG2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_DMA_CFG2` writer"]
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
    #[doc = "Bits 0:31 - Set this field to configure link address."]
    #[inline(always)]
    pub fn link_addr_aon(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - Set this field to configure link address."]
    #[inline(always)]
    pub fn link_addr_aon(&mut self) -> crate::FieldWriter<'_, BACKUP_DMA_CFG2_SPEC, 32, u32> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG2_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`BACKUP_DMA_CFG2` register"]
pub struct BACKUP_DMA_CFG2_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_DMA_CFG2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
