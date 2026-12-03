#[doc = "Register `APP_TRACEMEM_ENA` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APP_TRACEMEM_ENA` writer"]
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn app_tracemem_ena(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn app_tracemem_ena(&mut self) -> crate::BitWriter<'_, APP_TRACEMEM_ENA_SPEC> {
        <crate::BitWriter<'_, APP_TRACEMEM_ENA_SPEC>>::new(self, 0)
    }
}
#[doc = "`APP_TRACEMEM_ENA` register"]
pub struct APP_TRACEMEM_ENA_SPEC;
unsafe impl crate::RegisterSpec for APP_TRACEMEM_ENA_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
