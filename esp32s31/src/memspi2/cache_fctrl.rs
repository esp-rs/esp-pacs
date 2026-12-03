#[doc = "Register `CACHE_FCTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CACHE_FCTRL` writer"]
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
    pub fn axi_req_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn cache_usr_addr_4byte(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn cache_flash_usr_cmd(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fdin_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn fdout_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn faddr_dual(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn fdin_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn fdout_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn faddr_quad(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn arb_wei_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `ARB_REQ0_PRI` field.</div>"]
    #[inline(always)]
    pub fn arb_req_pri(&self, n: u8) -> crate::BitReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitReader>::new(((self.bits >> (n + 10)) & 1) != 0)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn arb_req_pri_iter(&self) -> crate::FieldArrayIter<u32, crate::BitReader> {
        crate::FieldArrayIter::new(self.bits, 10, 1, 1, 2)
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `ARB_REQ0_WEI` field.</div>"]
    #[inline(always)]
    pub fn arb_req_wei(&self, n: u8) -> crate::FieldReader {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldReader>::new(((self.bits >> (n * 4 + 12)) & 0x0f) as u8)
    }
    #[doc = "Iterator for array of:"]
    #[doc = ""]
    #[inline(always)]
    pub fn arb_req_wei_iter(&self) -> crate::FieldArrayIter<u32, crate::FieldReader> {
        crate::FieldArrayIter::new(self.bits, 12, 4, 0x0f, 2)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn same_aw_ar_addr_chk_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn close_axi_inf_en(&self) -> crate::BitReader {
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
    #[doc = "Bit 0"]
    #[inline(always)]
    pub fn axi_req_en(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1"]
    #[inline(always)]
    pub fn cache_usr_addr_4byte(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2"]
    #[inline(always)]
    pub fn cache_flash_usr_cmd(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3"]
    #[inline(always)]
    pub fn fdin_dual(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bit 4"]
    #[inline(always)]
    pub fn fdout_dual(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5"]
    #[inline(always)]
    pub fn faddr_dual(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 6"]
    #[inline(always)]
    pub fn fdin_quad(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7"]
    #[inline(always)]
    pub fn fdout_quad(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8"]
    #[inline(always)]
    pub fn faddr_quad(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 8)
    }
    #[doc = "Bit 9"]
    #[inline(always)]
    pub fn arb_wei_en(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 9)
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `ARB_REQ0_PRI` field.</div>"]
    #[inline(always)]
    pub fn arb_req_pri(&mut self, n: u8) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, n + 10)
    }
    #[doc = ""]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is number of field in register. `n == 0` corresponds to `ARB_REQ0_WEI` field.</div>"]
    #[inline(always)]
    pub fn arb_req_wei(&mut self, n: u8) -> crate::FieldWriter<'_, CACHE_FCTRL_SPEC, 4> {
        #[allow(clippy::no_effect)]
        [(); 2][n as usize];
        <crate::FieldWriter<'_, CACHE_FCTRL_SPEC, 4>>::new(self, n * 4 + 12)
    }
    #[doc = "Bit 30"]
    #[inline(always)]
    pub fn same_aw_ar_addr_chk_en(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 30)
    }
    #[doc = "Bit 31"]
    #[inline(always)]
    pub fn close_axi_inf_en(&mut self) -> crate::BitWriter<'_, CACHE_FCTRL_SPEC> {
        <crate::BitWriter<'_, CACHE_FCTRL_SPEC>>::new(self, 31)
    }
}
#[doc = "`CACHE_FCTRL` register"]
pub struct CACHE_FCTRL_SPEC;
unsafe impl crate::RegisterSpec for CACHE_FCTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xc000_0000;
}
