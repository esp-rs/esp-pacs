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
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn burst_limit_aon(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:11 - need_des"]
    #[inline(always)]
    pub fn read_interval_aon(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x7f) as u8)
    }
    #[doc = "Bits 12:21 - need_des"]
    #[inline(always)]
    pub fn link_backup_tout_thres_aon(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 12) & 0x03ff) as u16)
    }
    #[doc = "Bits 22:31 - need_des"]
    #[inline(always)]
    pub fn link_tout_thres_aon(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 22) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:4 - need_des"]
    #[inline(always)]
    pub fn burst_limit_aon(&mut self) -> crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 5> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 5>>::new(self, 0)
    }
    #[doc = "Bits 5:11 - need_des"]
    #[inline(always)]
    pub fn read_interval_aon(&mut self) -> crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 7> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 7>>::new(self, 5)
    }
    #[doc = "Bits 12:21 - need_des"]
    #[inline(always)]
    pub fn link_backup_tout_thres_aon(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 10, u16>>::new(self, 12)
    }
    #[doc = "Bits 22:31 - need_des"]
    #[inline(always)]
    pub fn link_tout_thres_aon(&mut self) -> crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 10, u16> {
        <crate::FieldWriter<'_, BACKUP_DMA_CFG0_SPEC, 10, u16>>::new(self, 22)
    }
}
#[doc = "`BACKUP_DMA_CFG0` register"]
pub struct BACKUP_DMA_CFG0_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_DMA_CFG0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x1906_414a;
}
