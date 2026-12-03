#[doc = "Register `TOUCH_WORK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_WORK` writer"]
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
    #[doc = "Bits 16:18 - need_des"]
    #[inline(always)]
    pub fn div_num2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 7) as u8)
    }
    #[doc = "Bits 19:21 - need_des"]
    #[inline(always)]
    pub fn div_num1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 19) & 7) as u8)
    }
    #[doc = "Bits 22:24 - need_des"]
    #[inline(always)]
    pub fn div_num0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 7) as u8)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn touch_out_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn touch_out_gate(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 16:18 - need_des"]
    #[inline(always)]
    pub fn div_num2(&mut self) -> crate::FieldWriter<'_, TOUCH_WORK_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_WORK_SPEC, 3>>::new(self, 16)
    }
    #[doc = "Bits 19:21 - need_des"]
    #[inline(always)]
    pub fn div_num1(&mut self) -> crate::FieldWriter<'_, TOUCH_WORK_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_WORK_SPEC, 3>>::new(self, 19)
    }
    #[doc = "Bits 22:24 - need_des"]
    #[inline(always)]
    pub fn div_num0(&mut self) -> crate::FieldWriter<'_, TOUCH_WORK_SPEC, 3> {
        <crate::FieldWriter<'_, TOUCH_WORK_SPEC, 3>>::new(self, 22)
    }
    #[doc = "Bit 25 - need_des"]
    #[inline(always)]
    pub fn touch_out_sel(&mut self) -> crate::BitWriter<'_, TOUCH_WORK_SPEC> {
        <crate::BitWriter<'_, TOUCH_WORK_SPEC>>::new(self, 25)
    }
    #[doc = "Bit 26 - need_des"]
    #[inline(always)]
    pub fn touch_out_reset(&mut self) -> crate::BitWriter<'_, TOUCH_WORK_SPEC> {
        <crate::BitWriter<'_, TOUCH_WORK_SPEC>>::new(self, 26)
    }
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn touch_out_gate(&mut self) -> crate::BitWriter<'_, TOUCH_WORK_SPEC> {
        <crate::BitWriter<'_, TOUCH_WORK_SPEC>>::new(self, 27)
    }
}
#[doc = "`TOUCH_WORK` register"]
pub struct TOUCH_WORK_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_WORK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
