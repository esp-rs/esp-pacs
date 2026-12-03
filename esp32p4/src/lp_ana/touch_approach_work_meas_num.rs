#[doc = "Register `TOUCH_APPROACH_WORK_MEAS_NUM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_APPROACH_WORK_MEAS_NUM` writer"]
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
    #[doc = "Bits 0:9 - need_des"]
    #[inline(always)]
    pub fn touch_approach_meas_num2(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x03ff) as u16)
    }
    #[doc = "Bits 10:19 - need_des"]
    #[inline(always)]
    pub fn touch_approach_meas_num1(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 10) & 0x03ff) as u16)
    }
    #[doc = "Bits 20:29 - need_des"]
    #[inline(always)]
    pub fn touch_approach_meas_num0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 20) & 0x03ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:9 - need_des"]
    #[inline(always)]
    pub fn touch_approach_meas_num2(
        &mut self,
    ) -> crate::FieldWriter<'_, TOUCH_APPROACH_WORK_MEAS_NUM_SPEC, 10, u16> {
        <crate::FieldWriter<'_, TOUCH_APPROACH_WORK_MEAS_NUM_SPEC, 10, u16>>::new(self, 0)
    }
    #[doc = "Bits 10:19 - need_des"]
    #[inline(always)]
    pub fn touch_approach_meas_num1(
        &mut self,
    ) -> crate::FieldWriter<'_, TOUCH_APPROACH_WORK_MEAS_NUM_SPEC, 10, u16> {
        <crate::FieldWriter<'_, TOUCH_APPROACH_WORK_MEAS_NUM_SPEC, 10, u16>>::new(self, 10)
    }
    #[doc = "Bits 20:29 - need_des"]
    #[inline(always)]
    pub fn touch_approach_meas_num0(
        &mut self,
    ) -> crate::FieldWriter<'_, TOUCH_APPROACH_WORK_MEAS_NUM_SPEC, 10, u16> {
        <crate::FieldWriter<'_, TOUCH_APPROACH_WORK_MEAS_NUM_SPEC, 10, u16>>::new(self, 20)
    }
}
#[doc = "`TOUCH_APPROACH_WORK_MEAS_NUM` register"]
pub struct TOUCH_APPROACH_WORK_MEAS_NUM_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_APPROACH_WORK_MEAS_NUM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0641_9064;
}
