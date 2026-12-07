#[doc = "Register `IO_MUX` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IO_MUX` writer"]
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
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn pull_ldo_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bits 28:30 - need_des"]
    #[inline(always)]
    pub fn pull_ldo(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 7) as u8)
    }
    #[doc = "Bit 31 - bypass hp iomux reset from hp system reset event 1: bypass 0: no operation"]
    #[inline(always)]
    pub fn reset_disable(&self) -> crate::BitReader {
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
    #[doc = "Bit 27 - need_des"]
    #[inline(always)]
    pub fn pull_ldo_en(&mut self) -> crate::BitWriter<'_, IO_MUX_SPEC> {
        <crate::BitWriter<'_, IO_MUX_SPEC>>::new(self, 27)
    }
    #[doc = "Bits 28:30 - need_des"]
    #[inline(always)]
    pub fn pull_ldo(&mut self) -> crate::FieldWriter<'_, IO_MUX_SPEC, 3> {
        <crate::FieldWriter<'_, IO_MUX_SPEC, 3>>::new(self, 28)
    }
    #[doc = "Bit 31 - bypass hp iomux reset from hp system reset event 1: bypass 0: no operation"]
    #[inline(always)]
    pub fn reset_disable(&mut self) -> crate::BitWriter<'_, IO_MUX_SPEC> {
        <crate::BitWriter<'_, IO_MUX_SPEC>>::new(self, 31)
    }
}
#[doc = "`IO_MUX` register"]
pub struct IO_MUX_SPEC;
unsafe impl crate::RegisterSpec for IO_MUX_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
