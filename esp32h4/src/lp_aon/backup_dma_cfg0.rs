#[doc = "Register `BACKUP_DMA_CFG0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_DMA_CFG0` writer"]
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
    #[doc = "Bits 0:4 - Set this field to configure max value of burst in signle transfer."]
    #[inline(always)]
    pub fn burst_limit_aon(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:11 - Set this field to configure read registers' interval time in reading mode."]
    #[inline(always)]
    pub fn read_interval_aon(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x7f) as u8)
    }
    #[doc = "Bits 12:15 - Set this field to configure link address."]
    #[inline(always)]
    pub fn branch_link_length_aon(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bits 16:18 - regdma error code"]
    #[inline(always)]
    pub fn regdma_error(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - Set this field to configure max value of burst in signle transfer."]
    #[inline(always)]
    pub fn burst_limit_aon(&mut self) -> crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 5> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:11 - Set this field to configure read registers' interval time in reading mode."]
    #[inline(always)]
    pub fn read_interval_aon(&mut self) -> crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 7> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 7>>::new(self, 5)
    }
    #[doc = "Bits 12:15 - Set this field to configure link address."]
    #[inline(always)]
    pub fn branch_link_length_aon(&mut self) -> crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 4> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 4>>::new(self, 12)
    }
}
#[doc = "`BACKUP_DMA_CFG0` register"]
pub struct BACKUP_DMA_CFG0_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_DMA_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x014a;
}
