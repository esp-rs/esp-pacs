#[doc = "Register `TRIGGER` writer"]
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
    #[doc = "Bit 0 - Start tigger typical rma. \\\\"]
    #[inline(always)]
    pub fn start(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Rma load done. \\\\"]
    #[inline(always)]
    pub fn load(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Rma gain done. \\\\"]
    #[inline(always)]
    pub fn gain(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Rma usc done. \\\\"]
    #[inline(always)]
    pub fn usc(&mut self) -> crate::BitWriter<'_, TRIGGER_SPEC> {
        <crate::BitWriter<'_, TRIGGER_SPEC>>::new(self, 3)
    }
}
#[doc = "`TRIGGER` register"]
pub struct TRIGGER_SPEC;
unsafe impl crate::RegisterSpec for TRIGGER_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
