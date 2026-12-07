#[doc = "Register `CORE_1_PIF_PMS_CONSTRAIN_2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CORE_1_PIF_PMS_CONSTRAIN_2` writer"]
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
    #[doc = "Bits 0:1 - Core1 access bt permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_bt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 4:5 - Core1 access i2c_ext0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_i2c_ext0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Core1 access uhci0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_uhci0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 8:9 - Core1 access slchost permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_slchost(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 3) as u8)
    }
    #[doc = "Bits 10:11 - Core1 access rmt permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_rmt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 3) as u8)
    }
    #[doc = "Bits 12:13 - Core1 access pcnt permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_pcnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 3) as u8)
    }
    #[doc = "Bits 14:15 - Core1 access slc permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_slc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 14) & 3) as u8)
    }
    #[doc = "Bits 16:17 - Core1 access ledc permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_ledc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
    #[doc = "Bits 18:19 - Core1 access backup permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_backup(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 18) & 3) as u8)
    }
    #[doc = "Bits 22:23 - Core1 access bb permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_bb(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 3) as u8)
    }
    #[doc = "Bits 24:25 - Core1 access pwm0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_pwm0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 3) as u8)
    }
    #[doc = "Bits 26:27 - Core1 access timergroup permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_timergroup(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 3) as u8)
    }
    #[doc = "Bits 28:29 - Core1 access timergroup1 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_timergroup1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 3) as u8)
    }
    #[doc = "Bits 30:31 - Core1 access systimer permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_systimer(&self) -> crate::FieldReader {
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
    #[doc = "Bits 0:1 - Core1 access bt permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_bt(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 4:5 - Core1 access i2c_ext0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_i2c_ext0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - Core1 access uhci0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_uhci0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 6)
    }
    #[doc = "Bits 8:9 - Core1 access slchost permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_slchost(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 8)
    }
    #[doc = "Bits 10:11 - Core1 access rmt permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_rmt(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 10)
    }
    #[doc = "Bits 12:13 - Core1 access pcnt permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_pcnt(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 12)
    }
    #[doc = "Bits 14:15 - Core1 access slc permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_slc(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 14)
    }
    #[doc = "Bits 16:17 - Core1 access ledc permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_ledc(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 16)
    }
    #[doc = "Bits 18:19 - Core1 access backup permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_backup(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 18)
    }
    #[doc = "Bits 22:23 - Core1 access bb permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_bb(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 22)
    }
    #[doc = "Bits 24:25 - Core1 access pwm0 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_pwm0(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 24)
    }
    #[doc = "Bits 26:27 - Core1 access timergroup permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_timergroup(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 26)
    }
    #[doc = "Bits 28:29 - Core1 access timergroup1 permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_timergroup1(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 28)
    }
    #[doc = "Bits 30:31 - Core1 access systimer permission in world0."]
    #[inline(always)]
    pub fn core_1_pif_pms_constrain_world_0_systimer(
        &mut self,
    ) -> crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2> {
        <crate::FieldWriter<'_, CORE_1_PIF_PMS_CONSTRAIN_2_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`CORE_1_PIF_PMS_CONSTRAIN_2` register"]
pub struct CORE_1_PIF_PMS_CONSTRAIN_2_SPEC;
unsafe impl crate::RegisterSpec for CORE_1_PIF_PMS_CONSTRAIN_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffcf_fff3;
}
