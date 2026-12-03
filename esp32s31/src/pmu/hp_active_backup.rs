#[doc = "Register `HP_ACTIVE_BACKUP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_ACTIVE_BACKUP` writer"]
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
    #[doc = "Bits 4:5 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_backup_modem_clk_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_backup_modem_clk_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn hp_active_retention_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_retention_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_retention_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bits 14:15 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_backup_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_backup_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:22 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_backup_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 0x1f) as u8)
    }
    #[doc = "Bits 23:27 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_backup_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 23) & 0x1f) as u8)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_backup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_backup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 4:5 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_backup_modem_clk_code(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_backup_modem_clk_code(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn hp_active_retention_mode(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_retention_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC>>::new(self, 11)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_retention_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_backup_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_backup_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:22 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_backup_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 5> {
        <crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 5>>::new(self, 18)
    }
    #[doc = "Bits 23:27 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_backup_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 5> {
        <crate::FieldWriter<'_, HP_ACTIVE_BACKUP_SPEC, 5>>::new(self, 23)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2active_backup_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_modem2active_backup_en(&mut self) -> crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_ACTIVE_BACKUP_SPEC>>::new(self, 30)
    }
}
#[doc = "`HP_ACTIVE_BACKUP` register"]
pub struct HP_ACTIVE_BACKUP_SPEC;
unsafe impl crate::RegisterSpec for HP_ACTIVE_BACKUP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
