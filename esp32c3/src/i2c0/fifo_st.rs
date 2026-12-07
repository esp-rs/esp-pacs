#[doc = "Register `FIFO_ST` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:4 - reg_rxfifo_raddr"]
    #[inline(always)]
    pub fn rxfifo_raddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - reg_rxfifo_waddr"]
    #[inline(always)]
    pub fn rxfifo_waddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:14 - reg_txfifo_raddr"]
    #[inline(always)]
    pub fn txfifo_raddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bits 15:19 - reg_txfifo_waddr"]
    #[inline(always)]
    pub fn txfifo_waddr(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x1f) as u8)
    }
    #[doc = "Bits 22:29 - reg_slave_rw_point"]
    #[inline(always)]
    pub fn slave_rw_point(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 22) & 0xff) as u8)
    }
}
#[doc = "`FIFO_ST` register"]
pub struct FIFO_ST_SPEC;
unsafe impl crate::RegisterSpec for FIFO_ST_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
