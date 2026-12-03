#[doc = "Register `BT_LPCK_DIV_INT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BT_LPCK_DIV_INT` writer"]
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
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn bt_lpck_div_num(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn btextwakeup_req(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:11"]
    #[inline(always)]
    pub fn bt_lpck_div_num(&mut self) -> crate::FieldWriter<'_, BT_LPCK_DIV_INT_SPEC, 12, u16> {
        <crate::FieldWriter<'_, BT_LPCK_DIV_INT_SPEC, 12, u16>>::new(self, 0)
    }
    #[doc = "Bit 12"]
    #[inline(always)]
    pub fn btextwakeup_req(&mut self) -> crate::BitWriter<'_, BT_LPCK_DIV_INT_SPEC> {
        <crate::BitWriter<'_, BT_LPCK_DIV_INT_SPEC>>::new(self, 12)
    }
}
#[doc = "`BT_LPCK_DIV_INT` register"]
pub struct BT_LPCK_DIV_INT_SPEC;
unsafe impl crate::RegisterSpec for BT_LPCK_DIV_INT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xff;
}
