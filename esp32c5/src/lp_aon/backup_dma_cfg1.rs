#[doc = "Register `BACKUP_DMA_CFG1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_DMA_CFG1` writer"]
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
    #[doc = "Bits 0:9 - Set this field to configure the number of consecutive links of link list."]
    #[inline(always)]
    pub fn link_wait_tout_thres_aon(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - Set this field to configure maximum waiting time in waiting mode."]
    #[inline(always)]
    pub fn link_work_tout_thres_aon(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x03ff) as u16)
    }
    #[doc = "Bits 20:29 - Set this field to configure maximum waiting time in backup mode."]
    #[inline(always)]
    pub fn link_backup_tout_thres_aon(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 20) & 0x03ff) as u16)
    }
    #[doc = "Bit 31 - reserved"]
    #[inline(always)]
    pub fn aon_bypass(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - Set this field to configure the number of consecutive links of link list."]
    #[inline(always)]
    pub fn link_wait_tout_thres_aon(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_DMA_CFG1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG1_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:19 - Set this field to configure maximum waiting time in waiting mode."]
    #[inline(always)]
    pub fn link_work_tout_thres_aon(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_DMA_CFG1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG1_SPEC, 10, u16>>::new(self, 10)
    }
    #[doc = "Bits 20:29 - Set this field to configure maximum waiting time in backup mode."]
    #[inline(always)]
    pub fn link_backup_tout_thres_aon(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_DMA_CFG1_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG1_SPEC, 10, u16>>::new(self, 20)
    }
    #[doc = "Bit 31 - reserved"]
    #[inline(always)]
    pub fn aon_bypass(&mut self) -> crate::BitWriter<'_, BACKUP_DMA_CFG1_SPEC> {
        <crate::BitWriter<'_, BACKUP_DMA_CFG1_SPEC>>::new(self, 31)
    }
}
#[doc = "`BACKUP_DMA_CFG1` register"]
pub struct BACKUP_DMA_CFG1_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_DMA_CFG1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0641_9064;
}
