#[doc = "Register `TOUCH_CLR` writer"]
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
    #[doc = "Bits 0:14 - need_des"]
    #[inline(always)]
    pub fn touch_channel_clr(&mut self) -> crate::FieldWriter<'_, TOUCH_CLR_SPEC, 15, u16> {
        <crate::FieldWriter<'_, TOUCH_CLR_SPEC, 15, u16>>::new(self, 0)
    }
    #[doc = "Bit 15 - need_des"]
    #[inline(always)]
    pub fn touch_status_clr(&mut self) -> crate::BitWriter<'_, TOUCH_CLR_SPEC> {
        <crate::BitWriter<'_, TOUCH_CLR_SPEC>>::new(self, 15)
    }
}
#[doc = "`TOUCH_CLR` register"]
pub struct TOUCH_CLR_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_CLR_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
