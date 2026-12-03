#[doc = "Register `WORLD_UPDATE` writer"]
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
    #[doc = "Bits 0:31 - This field is used to update configuration completed, can write any value,the hardware only checks the write operation of this register and does not case about its value"]
    #[inline(always)]
    pub fn update(&mut self) -> crate::FieldWriter<'_, WORLD_UPDATE_SPEC, 32, u32> {
        <crate::FieldWriter<'_, WORLD_UPDATE_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`WORLD_UPDATE` register"]
pub struct WORLD_UPDATE_SPEC;
unsafe impl crate::RegisterSpec for WORLD_UPDATE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
