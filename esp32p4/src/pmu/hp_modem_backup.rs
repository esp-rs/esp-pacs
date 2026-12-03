#[doc = "Register `HP_MODEM_BACKUP` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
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
    pub fn hp_sleep2modem_backup_modem_clk_code(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_MODEM_BACKUP_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bit 10 - need_des"]
    #[inline(always)]
    pub fn hp_modem_retention_mode(&mut self) -> crate::BitWriter<'_, HP_MODEM_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_BACKUP_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2modem_retention_en(&mut self) -> crate::BitWriter<'_, HP_MODEM_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_BACKUP_SPEC>>::new(self, 11)
    }
    #[doc = "Bits 14:15 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2modem_backup_clk_sel(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_BACKUP_SPEC, 2> {
        <crate::FieldWriter<'_, HP_MODEM_BACKUP_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 20:22 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2modem_backup_mode(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_MODEM_BACKUP_SPEC, 3> {
        <crate::FieldWriter<'_, HP_MODEM_BACKUP_SPEC, 3>>::new(self, 20)
    }
    #[doc = "Bit 29 - need_des"]
    #[inline(always)]
    pub fn hp_sleep2modem_backup_en(&mut self) -> crate::BitWriter<'_, HP_MODEM_BACKUP_SPEC> {
        <crate::BitWriter<'_, HP_MODEM_BACKUP_SPEC>>::new(self, 29)
    }
}
#[doc = "`HP_MODEM_BACKUP` register"]
pub struct HP_MODEM_BACKUP_SPEC;
unsafe impl crate::RegisterSpec for HP_MODEM_BACKUP_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
