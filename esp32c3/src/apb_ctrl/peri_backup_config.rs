#[doc = "Register `PERI_BACKUP_CONFIG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PERI_BACKUP_CONFIG` writer"]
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
    #[doc = "Bits 1:2 - reg_peri_backup_flow_err"]
    #[inline(always)]
    pub fn peri_backup_flow_err(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 4:8 - reg_peri_backup_burst_limit"]
    #[inline(always)]
    pub fn peri_backup_burst_limit(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x1f) as u8)
    }
    #[doc = "Bits 9:18 - reg_peri_backup_tout_thres"]
    #[inline(always)]
    pub fn peri_backup_tout_thres(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 9) & 0x03ff) as u16)
    }
    #[doc = "Bits 19:28 - reg_peri_backup_size"]
    #[inline(always)]
    pub fn peri_backup_size(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 19) & 0x03ff) as u16)
    }
    #[doc = "Bit 30 - reg_peri_backup_to_mem"]
    #[inline(always)]
    pub fn peri_backup_to_mem(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - reg_peri_backup_ena"]
    #[inline(always)]
    pub fn peri_backup_ena(&self) -> crate::BitReader {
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
    #[doc = "Bits 4:8 - reg_peri_backup_burst_limit"]
    #[inline(always)]
    pub fn peri_backup_burst_limit(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_BACKUP_CONFIG_SPEC, 5> {
        <crate::FieldWriter<'_, PERI_BACKUP_CONFIG_SPEC, 5>>::new(self, 4)
    }
    #[doc = "Bits 9:18 - reg_peri_backup_tout_thres"]
    #[inline(always)]
    pub fn peri_backup_tout_thres(
        &mut self,
    ) -> crate::FieldWriter<'_, PERI_BACKUP_CONFIG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, PERI_BACKUP_CONFIG_SPEC, 10, u16>>::new(self, 9)
    }
    #[doc = "Bits 19:28 - reg_peri_backup_size"]
    #[inline(always)]
    pub fn peri_backup_size(&mut self) -> crate::FieldWriter<'_, PERI_BACKUP_CONFIG_SPEC, 10, u16> {
        <crate::FieldWriter<'_, PERI_BACKUP_CONFIG_SPEC, 10, u16>>::new(self, 19)
    }
    #[doc = "Bit 29 - reg_peri_backup_start"]
    #[inline(always)]
    pub fn peri_backup_start(&mut self) -> crate::BitWriter<'_, PERI_BACKUP_CONFIG_SPEC> {
        <crate::BitWriter<'_, PERI_BACKUP_CONFIG_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - reg_peri_backup_to_mem"]
    #[inline(always)]
    pub fn peri_backup_to_mem(&mut self) -> crate::BitWriter<'_, PERI_BACKUP_CONFIG_SPEC> {
        <crate::BitWriter<'_, PERI_BACKUP_CONFIG_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - reg_peri_backup_ena"]
    #[inline(always)]
    pub fn peri_backup_ena(&mut self) -> crate::BitWriter<'_, PERI_BACKUP_CONFIG_SPEC> {
        <crate::BitWriter<'_, PERI_BACKUP_CONFIG_SPEC>>::new(self, 31)
    }
}
#[doc = "`PERI_BACKUP_CONFIG` register"]
pub struct PERI_BACKUP_CONFIG_SPEC;
unsafe impl crate::RegisterSpec for PERI_BACKUP_CONFIG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x6480;
}
