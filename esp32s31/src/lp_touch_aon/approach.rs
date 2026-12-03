#[doc = "Register `APPROACH` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APPROACH` writer"]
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
    #[doc = "Bits 0:3 - need_des"]
    #[inline(always)]
    pub fn touch_approach_pad0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - need_des"]
    #[inline(always)]
    pub fn touch_approach_pad1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - need_des"]
    #[inline(always)]
    pub fn touch_approach_pad2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn touch_slp_approach_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 12) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - need_des"]
    #[inline(always)]
    pub fn touch_approach_pad0(&mut self) -> crate::FieldWriter<'_, APPROACH_SPEC, 4> {
        <crate::FieldWriter<'_, APPROACH_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - need_des"]
    #[inline(always)]
    pub fn touch_approach_pad1(&mut self) -> crate::FieldWriter<'_, APPROACH_SPEC, 4> {
        <crate::FieldWriter<'_, APPROACH_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bits 8:11 - need_des"]
    #[inline(always)]
    pub fn touch_approach_pad2(&mut self) -> crate::FieldWriter<'_, APPROACH_SPEC, 4> {
        <crate::FieldWriter<'_, APPROACH_SPEC, 4>>::new(self, 8)
    }
    #[doc = "Bit 12 - need_des"]
    #[inline(always)]
    pub fn touch_slp_approach_en(&mut self) -> crate::BitWriter<'_, APPROACH_SPEC> {
        <crate::BitWriter<'_, APPROACH_SPEC>>::new(self, 12)
    }
}
#[doc = "`APPROACH` register"]
pub struct APPROACH_SPEC;
unsafe impl crate::RegisterSpec for APPROACH_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0fff;
}
