#[doc = "Register `CLK_PWR_DECREASE` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CLK_PWR_DECREASE` writer"]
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
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn apb_hw_decrease_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn cpu_wfi_decrease_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - need_des"]
    #[inline(always)]
    pub fn apb_hw_decrease_div_num(&mut self) -> crate::FieldWriter<'_, CLK_PWR_DECREASE_SPEC, 8> {
        <crate::FieldWriter<'_, CLK_PWR_DECREASE_SPEC, 8>>::new(self, 0)
    }
    #[doc = "Bit 8 - need_des"]
    #[inline(always)]
    pub fn cpu_wfi_decrease_en(&mut self) -> crate::BitWriter<'_, CLK_PWR_DECREASE_SPEC> {
        <crate::BitWriter<'_, CLK_PWR_DECREASE_SPEC>>::new(self, 8)
    }
}
#[doc = "`CLK_PWR_DECREASE` register"]
pub struct CLK_PWR_DECREASE_SPEC;
unsafe impl crate::RegisterSpec for CLK_PWR_DECREASE_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
