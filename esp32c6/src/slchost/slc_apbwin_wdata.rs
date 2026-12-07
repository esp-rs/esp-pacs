#[doc = "Register `SLC_APBWIN_WDATA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SLC_APBWIN_WDATA` writer"]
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
    #[doc = "Bits 0:31 - *******Description***********"]
    #[inline(always)]
    pub fn slc_apbwin_wdata(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - *******Description***********"]
    #[inline(always)]
    pub fn slc_apbwin_wdata(&mut self) -> crate::FieldWriter<'_, SLC_APBWIN_WDATA_SPEC, 32, u32> {
        <crate::FieldWriter<'_, SLC_APBWIN_WDATA_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`SLC_APBWIN_WDATA` register"]
pub struct SLC_APBWIN_WDATA_SPEC;
unsafe impl crate::RegisterSpec for SLC_APBWIN_WDATA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
