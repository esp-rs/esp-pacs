#[doc = "Register `HP_SLEEP_BACKUP` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_SLEEP_BACKUP` writer"]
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
    #[doc = "Bits 6:7 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_backup_modem_clk_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_backup_modem_clk_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn hp_sleep_retention_mode(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_retention_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_retention_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 16:17 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_backup_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_backup_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 20:24 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_backup_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x1f) as u8)
    }
    #[doc = "Bits 25:29 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_backup_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 25) & 0x1f) as u8)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_backup_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_backup_en(&self) -> crate::BitReader {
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
    #[doc = "Bits 6:7 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_backup_modem_clk_code(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_backup_modem_clk_code(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn hp_sleep_retention_mode(&mut self) -> crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_retention_en(&mut self) -> crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC>>::new(self, 12)
    }
    #[doc = "Bit 13 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_retention_en(&mut self) -> crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 16:17 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_backup_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_backup_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 20:24 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_backup_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 5> {
        <crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 5>>::new(self, 20)
    }
    #[doc = "Bits 25:29 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_backup_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 5> {
        <crate::FieldWriter<'_, HP_SLEEP_BACKUP_SPEC, 5>>::new(self, 25)
    }
    #[doc = "Bit 30 - need_des"]
    #[inline(always)]
    pub fn hp_modem2sleep_backup_en(&mut self) -> crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn hp_active2sleep_backup_en(&mut self) -> crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_SLEEP_BACKUP_SPEC>>::new(self, 31)
    }
}
#[doc = "`HP_SLEEP_BACKUP` register"]
pub struct HP_SLEEP_BACKUP_SPEC;
unsafe impl crate::RegisterSpec for HP_SLEEP_BACKUP_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
