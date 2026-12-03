#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_2` writer"]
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
    #[doc = "Bits 0:1 - BackUp access bt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - BackUp access i2c_ext0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c_ext0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - BackUp access uhci0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uhci0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - BackUp access slchost permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_slchost(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - BackUp access rmt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rmt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - BackUp access pcnt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pcnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - BackUp access slc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_slc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - BackUp access ledc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_ledc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - BackUp access backup permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_backup(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 22:23 - BackUp access bb permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bb(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - BackUp access pwm0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pwm0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - BackUp access timergroup permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timergroup(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - BackUp access timergroup1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timergroup1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - BackUp access systimer permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_systimer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - BackUp access bt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bt(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 4:5 - BackUp access i2c_ext0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_i2c_ext0(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - BackUp access uhci0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_uhci0(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - BackUp access slchost permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_slchost(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - BackUp access rmt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rmt(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - BackUp access pcnt permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pcnt(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - BackUp access slc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_slc(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - BackUp access ledc permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_ledc(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - BackUp access backup permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_backup(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 22:23 - BackUp access bb permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_bb(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:25 - BackUp access pwm0 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_pwm0(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - BackUp access timergroup permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timergroup(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - BackUp access timergroup1 permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_timergroup1(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - BackUp access systimer permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_systimer(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`BACKUP_BUS_PMS_CONSTRAIN_2` register"]
pub struct BACKUP_BUS_PMS_CONSTRAIN_2_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_BUS_PMS_CONSTRAIN_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffcf_fff3;
}
