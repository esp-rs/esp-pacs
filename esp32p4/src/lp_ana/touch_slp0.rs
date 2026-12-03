#[doc = "Register `TOUCH_SLP0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TOUCH_SLP0` writer"]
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
    #[doc = "Bits 0:15 - need_des"]
    #[inline(always)]
    pub fn touch_slp_th0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 17:20 - need_des"]
    #[inline(always)]
    pub fn touch_slp_pad(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 17) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - need_des"]
    #[inline(always)]
    pub fn touch_slp_th0(&mut self) -> crate::FieldWriter<'_, TOUCH_SLP0_SPEC, 16, u16> {
        <crate::FieldWriter<'_, TOUCH_SLP0_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bit 16 - need_des"]
    #[inline(always)]
    pub fn touch_slp_channel_clr(&mut self) -> crate::BitWriter<'_, TOUCH_SLP0_SPEC> {
        <crate::BitWriter<'_, TOUCH_SLP0_SPEC>>::new(self, 16)
    }
    #[doc = "Bits 17:20 - need_des"]
    #[inline(always)]
    pub fn touch_slp_pad(&mut self) -> crate::FieldWriter<'_, TOUCH_SLP0_SPEC, 4> {
        <crate::FieldWriter<'_, TOUCH_SLP0_SPEC, 4>>::new(self, 17)
    }
}
#[doc = "`TOUCH_SLP0` register"]
pub struct TOUCH_SLP0_SPEC;
unsafe impl crate::RegisterSpec for TOUCH_SLP0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x001e_0000;
}
