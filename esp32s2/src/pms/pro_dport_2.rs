#[doc = "Register `PRO_DPORT_2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `PRO_DPORT_2` writer"]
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
    #[doc = "Bits 0:17 - Configure read-protection address 0."]
    #[inline(always)]
    pub fn pro_dport_reserve_fifo_0(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x0003_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:17 - Configure read-protection address 0."]
    #[inline(always)]
    pub fn pro_dport_reserve_fifo_0(
        &mut self,
    ) -> crate::FieldWriter<'_, PRO_DPORT_2_SPEC, 18, u32> {
        <crate::FieldWriter<'_, PRO_DPORT_2_SPEC, 18, u32>>::new(self, 0)
    }
}
#[doc = "`PRO_DPORT_2` register"]
pub struct PRO_DPORT_2_SPEC;
unsafe impl crate::RegisterSpec for PRO_DPORT_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
