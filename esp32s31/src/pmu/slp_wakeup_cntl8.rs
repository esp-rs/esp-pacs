#[doc = "Register `SLP_WAKEUP_CNTL8` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLP_WAKEUP_CNTL8` writer"]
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
    #[doc = "Bits 0:2 - need_des"]
    #[inline(always)]
    pub fn pd_top_pu_delt_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - need_des"]
    #[inline(always)]
    pub fn pd_hp_cpu_pu_delt_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bits 6:8 - need_des"]
    #[inline(always)]
    pub fn pd_modem_top_pu_delt_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 7) as u8)
    }
    #[doc = "Bits 9:11 - need_des"]
    #[inline(always)]
    pub fn pd_modem_pwr_pu_delt_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 7) as u8)
    }
    #[doc = "Bits 12:14 - need_des"]
    #[inline(always)]
    pub fn pd_hp_cnnt_pu_delt_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 12) & 7) as u8)
    }
    #[doc = "Bits 15:17 - need_des"]
    #[inline(always)]
    pub fn pd_hp_alive_pu_delt_timer(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - need_des"]
    #[inline(always)]
    pub fn pd_top_pu_delt_timer(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - need_des"]
    #[inline(always)]
    pub fn pd_hp_cpu_pu_delt_timer(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3>>::new(self, 3)
    }
    #[doc = "Bits 6:8 - need_des"]
    #[inline(always)]
    pub fn pd_modem_top_pu_delt_timer(
        &mut self,
    ) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3>>::new(self, 6)
    }
    #[doc = "Bits 9:11 - need_des"]
    #[inline(always)]
    pub fn pd_modem_pwr_pu_delt_timer(
        &mut self,
    ) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3>>::new(self, 9)
    }
    #[doc = "Bits 12:14 - need_des"]
    #[inline(always)]
    pub fn pd_hp_cnnt_pu_delt_timer(&mut self) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3>>::new(self, 12)
    }
    #[doc = "Bits 15:17 - need_des"]
    #[inline(always)]
    pub fn pd_hp_alive_pu_delt_timer(
        &mut self,
    ) -> crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3> {
        <crate::FieldWriter<'_, SLP_WAKEUP_CNTL8_SPEC, 3>>::new(self, 15)
    }
}
#[doc = "`SLP_WAKEUP_CNTL8` register"]
pub struct SLP_WAKEUP_CNTL8_SPEC;
unsafe impl crate::RegisterSpec for SLP_WAKEUP_CNTL8_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
