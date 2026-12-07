#[doc = "Register `SW_READ_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SW_READ_ST` writer"]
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
    #[doc = "Bit 0 - sw random data st"]
    #[inline(always)]
    pub fn sw_data_valid(&self) -> crate::BitReader {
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
    #[doc = "Bit 1 - sw read random req"]
    #[inline(always)]
    pub fn sw_random_req(&mut self) -> crate::BitWriter<'_, SW_READ_ST_SPEC> {
        <crate::BitWriter<'_, SW_READ_ST_SPEC>>::new(self, 1)
    }
}
#[doc = "`SW_READ_ST` register"]
pub struct SW_READ_ST_SPEC;
unsafe impl crate::RegisterSpec for SW_READ_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
