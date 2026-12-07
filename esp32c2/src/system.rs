#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - cpu_peripheral clock gating register"]
    #[inline(always)]
    pub const fn cpu_peri_clk_en(self) -> CPU_PERI_CLK_EN {
        unsafe { <CPU_PERI_CLK_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - cpu_peripheral reset register"]
    #[inline(always)]
    pub const fn cpu_peri_rst_en(self) -> CPU_PERI_RST_EN {
        unsafe { <CPU_PERI_RST_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - cpu clock config register"]
    #[inline(always)]
    pub const fn cpu_per_conf(self) -> CPU_PER_CONF {
        unsafe { <CPU_PER_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - memory power down mask register"]
    #[inline(always)]
    pub const fn mem_pd_mask(self) -> MEM_PD_MASK {
        unsafe { <MEM_PD_MASK>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - peripheral clock gating register"]
    #[inline(always)]
    pub const fn perip_clk_en0(self) -> PERIP_CLK_EN0 {
        unsafe { <PERIP_CLK_EN0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - peripheral clock gating register"]
    #[inline(always)]
    pub const fn perip_clk_en1(self) -> PERIP_CLK_EN1 {
        unsafe { <PERIP_CLK_EN1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - reserved"]
    #[inline(always)]
    pub const fn perip_rst_en0(self) -> PERIP_RST_EN0 {
        unsafe { <PERIP_RST_EN0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - peripheral reset register"]
    #[inline(always)]
    pub const fn perip_rst_en1(self) -> PERIP_RST_EN1 {
        unsafe { <PERIP_RST_EN1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - clock config register"]
    #[inline(always)]
    pub const fn bt_lpck_div_int(self) -> BT_LPCK_DIV_INT {
        unsafe { <BT_LPCK_DIV_INT>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - low power clock configuration register"]
    #[inline(always)]
    pub const fn bt_lpck_div_frac(self) -> BT_LPCK_DIV_FRAC {
        unsafe { <BT_LPCK_DIV_FRAC>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28..0x38 - interrupt generate register"]
    #[inline(always)]
    pub const fn cpu_intr_from_cpu(self, n: usize) -> CPU_INTR_FROM_CPU {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CPU_INTR_FROM_CPU>::from_ptr(self.ptr.wrapping_add(40 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x28..0x38 - interrupt generate register"]
    #[inline(always)]
    pub fn cpu_intr_from_cpu_iter(self) -> crate::ArrayIter<CPU_INTR_FROM_CPU> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(40), 4, 4) }
    }
    #[doc = "0x38 - rsa memory power control register"]
    #[inline(always)]
    pub const fn rsa_pd_ctrl(self) -> RSA_PD_CTRL {
        unsafe { <RSA_PD_CTRL>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - edma clcok and reset register"]
    #[inline(always)]
    pub const fn edma_ctrl(self) -> EDMA_CTRL {
        unsafe { <EDMA_CTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - cache control register"]
    #[inline(always)]
    pub const fn cache_control(self) -> CACHE_CONTROL {
        unsafe { <CACHE_CONTROL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - SYSTEM_EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_REG"]
    #[inline(always)]
    pub const fn external_device_encrypt_decrypt_control(
        self,
    ) -> EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL {
        unsafe {
            <EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL>::from_ptr(self.ptr.wrapping_add(68).cast())
        }
    }
    #[doc = "0x48 - fast memory config register"]
    #[inline(always)]
    pub const fn rtc_fastmem_config(self) -> RTC_FASTMEM_CONFIG {
        unsafe { <RTC_FASTMEM_CONFIG>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - reserved"]
    #[inline(always)]
    pub const fn rtc_fastmem_crc(self) -> RTC_FASTMEM_CRC {
        unsafe { <RTC_FASTMEM_CRC>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - eco register"]
    #[inline(always)]
    pub const fn redundant_eco_ctrl(self) -> REDUNDANT_ECO_CTRL {
        unsafe { <REDUNDANT_ECO_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - system clock config register"]
    #[inline(always)]
    pub const fn sysclk_conf(self) -> SYSCLK_CONF {
        unsafe { <SYSCLK_CONF>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - mem pvt register"]
    #[inline(always)]
    pub const fn mem_pvt(self) -> MEM_PVT {
        unsafe { <MEM_PVT>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_lvt_conf(self) -> COMB_PVT_LVT_CONF {
        unsafe { <COMB_PVT_LVT_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_nvt_conf(self) -> COMB_PVT_NVT_CONF {
        unsafe { <COMB_PVT_NVT_CONF>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_hvt_conf(self) -> COMB_PVT_HVT_CONF {
        unsafe { <COMB_PVT_HVT_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_lvt_site0(self) -> COMB_PVT_ERR_LVT_SITE0 {
        unsafe { <COMB_PVT_ERR_LVT_SITE0>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_nvt_site0(self) -> COMB_PVT_ERR_NVT_SITE0 {
        unsafe { <COMB_PVT_ERR_NVT_SITE0>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_hvt_site0(self) -> COMB_PVT_ERR_HVT_SITE0 {
        unsafe { <COMB_PVT_ERR_HVT_SITE0>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_lvt_site1(self) -> COMB_PVT_ERR_LVT_SITE1 {
        unsafe { <COMB_PVT_ERR_LVT_SITE1>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_nvt_site1(self) -> COMB_PVT_ERR_NVT_SITE1 {
        unsafe { <COMB_PVT_ERR_NVT_SITE1>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_hvt_site1(self) -> COMB_PVT_ERR_HVT_SITE1 {
        unsafe { <COMB_PVT_ERR_HVT_SITE1>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_lvt_site2(self) -> COMB_PVT_ERR_LVT_SITE2 {
        unsafe { <COMB_PVT_ERR_LVT_SITE2>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_nvt_site2(self) -> COMB_PVT_ERR_NVT_SITE2 {
        unsafe { <COMB_PVT_ERR_NVT_SITE2>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_hvt_site2(self) -> COMB_PVT_ERR_HVT_SITE2 {
        unsafe { <COMB_PVT_ERR_HVT_SITE2>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_lvt_site3(self) -> COMB_PVT_ERR_LVT_SITE3 {
        unsafe { <COMB_PVT_ERR_LVT_SITE3>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_nvt_site3(self) -> COMB_PVT_ERR_NVT_SITE3 {
        unsafe { <COMB_PVT_ERR_NVT_SITE3>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - mem pvt register"]
    #[inline(always)]
    pub const fn comb_pvt_err_hvt_site3(self) -> COMB_PVT_ERR_HVT_SITE3 {
        unsafe { <COMB_PVT_ERR_HVT_SITE3>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0xffc - Version register"]
    #[inline(always)]
    pub const fn reg_date(self) -> REG_DATE {
        unsafe { <REG_DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "cpu_peripheral clock gating register\n\nRead-write, reset value `0`. Fields: [`R`](cpu_peri_clk_en::R), [`W`](cpu_peri_clk_en::W)."]
pub type CPU_PERI_CLK_EN = crate::Reg<cpu_peri_clk_en::CPU_PERI_CLK_EN_SPEC>;
#[doc = "cpu_peripheral clock gating register"]
pub mod cpu_peri_clk_en;
#[doc = "cpu_peripheral reset register\n\nRead-write, reset value `0xc0`. Fields: [`R`](cpu_peri_rst_en::R), [`W`](cpu_peri_rst_en::W)."]
pub type CPU_PERI_RST_EN = crate::Reg<cpu_peri_rst_en::CPU_PERI_RST_EN_SPEC>;
#[doc = "cpu_peripheral reset register"]
pub mod cpu_peri_rst_en;
#[doc = "cpu clock config register\n\nRead-write, reset value `0x0c`. Fields: [`R`](cpu_per_conf::R), [`W`](cpu_per_conf::W)."]
pub type CPU_PER_CONF = crate::Reg<cpu_per_conf::CPU_PER_CONF_SPEC>;
#[doc = "cpu clock config register"]
pub mod cpu_per_conf;
#[doc = "memory power down mask register\n\nRead-write, reset value `0x01`. Fields: [`R`](mem_pd_mask::R), [`W`](mem_pd_mask::W)."]
pub type MEM_PD_MASK = crate::Reg<mem_pd_mask::MEM_PD_MASK_SPEC>;
#[doc = "memory power down mask register"]
pub mod mem_pd_mask;
#[doc = "peripheral clock gating register\n\nRead-write, reset value `0x7100_2066`. Fields: [`R`](perip_clk_en0::R), [`W`](perip_clk_en0::W)."]
pub type PERIP_CLK_EN0 = crate::Reg<perip_clk_en0::PERIP_CLK_EN0_SPEC>;
#[doc = "peripheral clock gating register"]
pub mod perip_clk_en0;
#[doc = "peripheral clock gating register\n\nRead-write, reset value `0`. Fields: [`R`](perip_clk_en1::R), [`W`](perip_clk_en1::W)."]
pub type PERIP_CLK_EN1 = crate::Reg<perip_clk_en1::PERIP_CLK_EN1_SPEC>;
#[doc = "peripheral clock gating register"]
pub mod perip_clk_en1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](perip_rst_en0::R), [`W`](perip_rst_en0::W)."]
pub type PERIP_RST_EN0 = crate::Reg<perip_rst_en0::PERIP_RST_EN0_SPEC>;
#[doc = "reserved"]
pub mod perip_rst_en0;
#[doc = "peripheral reset register\n\nRead-write, reset value `0x46`. Fields: [`R`](perip_rst_en1::R), [`W`](perip_rst_en1::W)."]
pub type PERIP_RST_EN1 = crate::Reg<perip_rst_en1::PERIP_RST_EN1_SPEC>;
#[doc = "peripheral reset register"]
pub mod perip_rst_en1;
#[doc = "clock config register\n\nRead-write, reset value `0xff`. Fields: [`R`](bt_lpck_div_int::R), [`W`](bt_lpck_div_int::W)."]
pub type BT_LPCK_DIV_INT = crate::Reg<bt_lpck_div_int::BT_LPCK_DIV_INT_SPEC>;
#[doc = "clock config register"]
pub mod bt_lpck_div_int;
#[doc = "low power clock configuration register\n\nRead-write, reset value `0x0200_1001`. Fields: [`R`](bt_lpck_div_frac::R), [`W`](bt_lpck_div_frac::W)."]
pub type BT_LPCK_DIV_FRAC = crate::Reg<bt_lpck_div_frac::BT_LPCK_DIV_FRAC_SPEC>;
#[doc = "low power clock configuration register"]
pub mod bt_lpck_div_frac;
#[doc = "interrupt generate register\n\nRead-write, reset value `0`. Fields: [`R`](cpu_intr_from_cpu::R), [`W`](cpu_intr_from_cpu::W)."]
pub type CPU_INTR_FROM_CPU = crate::Reg<cpu_intr_from_cpu::CPU_INTR_FROM_CPU_SPEC>;
#[doc = "interrupt generate register"]
pub mod cpu_intr_from_cpu;
#[doc = "rsa memory power control register\n\nRead-write, reset value `0x01`. Fields: [`R`](rsa_pd_ctrl::R), [`W`](rsa_pd_ctrl::W)."]
pub type RSA_PD_CTRL = crate::Reg<rsa_pd_ctrl::RSA_PD_CTRL_SPEC>;
#[doc = "rsa memory power control register"]
pub mod rsa_pd_ctrl;
#[doc = "edma clcok and reset register\n\nRead-write, reset value `0x01`. Fields: [`R`](edma_ctrl::R), [`W`](edma_ctrl::W)."]
pub type EDMA_CTRL = crate::Reg<edma_ctrl::EDMA_CTRL_SPEC>;
#[doc = "edma clcok and reset register"]
pub mod edma_ctrl;
#[doc = "cache control register\n\nRead-write, reset value `0x05`. Fields: [`R`](cache_control::R), [`W`](cache_control::W)."]
pub type CACHE_CONTROL = crate::Reg<cache_control::CACHE_CONTROL_SPEC>;
#[doc = "cache control register"]
pub mod cache_control;
#[doc = "SYSTEM_EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_REG\n\nRead-write, reset value `0`. Fields: [`R`](external_device_encrypt_decrypt_control::R), [`W`](external_device_encrypt_decrypt_control::W)."]
pub type EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL = crate::Reg<
    external_device_encrypt_decrypt_control::EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_SPEC,
>;
#[doc = "SYSTEM_EXTERNAL_DEVICE_ENCRYPT_DECRYPT_CONTROL_REG"]
pub mod external_device_encrypt_decrypt_control;
#[doc = "fast memory config register\n\nRead-write, reset value `0x7ff0_0000`. Fields: [`R`](rtc_fastmem_config::R), [`W`](rtc_fastmem_config::W)."]
pub type RTC_FASTMEM_CONFIG = crate::Reg<rtc_fastmem_config::RTC_FASTMEM_CONFIG_SPEC>;
#[doc = "fast memory config register"]
pub mod rtc_fastmem_config;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](rtc_fastmem_crc::R)."]
pub type RTC_FASTMEM_CRC = crate::Reg<rtc_fastmem_crc::RTC_FASTMEM_CRC_SPEC>;
#[doc = "reserved"]
pub mod rtc_fastmem_crc;
#[doc = "eco register\n\nRead-write, reset value `0`. Fields: [`R`](redundant_eco_ctrl::R), [`W`](redundant_eco_ctrl::W)."]
pub type REDUNDANT_ECO_CTRL = crate::Reg<redundant_eco_ctrl::REDUNDANT_ECO_CTRL_SPEC>;
#[doc = "eco register"]
pub mod redundant_eco_ctrl;
#[doc = "clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "clock gating register"]
pub mod clock_gate;
#[doc = "system clock config register\n\nRead-write, reset value `0x01`. Fields: [`R`](sysclk_conf::R), [`W`](sysclk_conf::W)."]
pub type SYSCLK_CONF = crate::Reg<sysclk_conf::SYSCLK_CONF_SPEC>;
#[doc = "system clock config register"]
pub mod sysclk_conf;
#[doc = "mem pvt register\n\nRead-write, reset value `0x03`. Fields: [`R`](mem_pvt::R), [`W`](mem_pvt::W)."]
pub type MEM_PVT = crate::Reg<mem_pvt::MEM_PVT_SPEC>;
#[doc = "mem pvt register"]
pub mod mem_pvt;
#[doc = "mem pvt register\n\nRead-write, reset value `0x03`. Fields: [`R`](comb_pvt_lvt_conf::R), [`W`](comb_pvt_lvt_conf::W)."]
pub type COMB_PVT_LVT_CONF = crate::Reg<comb_pvt_lvt_conf::COMB_PVT_LVT_CONF_SPEC>;
#[doc = "mem pvt register"]
pub mod comb_pvt_lvt_conf;
pub use comb_pvt_lvt_conf as comb_pvt_nvt_conf;
pub use comb_pvt_lvt_conf as comb_pvt_hvt_conf;
pub use COMB_PVT_LVT_CONF as COMB_PVT_NVT_CONF;
pub use COMB_PVT_LVT_CONF as COMB_PVT_HVT_CONF;
#[doc = "mem pvt register\n\nRead-only, reset value `0`. Fields: [`R`](comb_pvt_err_lvt_site0::R)."]
pub type COMB_PVT_ERR_LVT_SITE0 = crate::Reg<comb_pvt_err_lvt_site0::COMB_PVT_ERR_LVT_SITE0_SPEC>;
#[doc = "mem pvt register"]
pub mod comb_pvt_err_lvt_site0;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_nvt_site0;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_hvt_site0;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_lvt_site1;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_nvt_site1;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_hvt_site1;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_lvt_site2;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_nvt_site2;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_hvt_site2;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_lvt_site3;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_nvt_site3;
pub use comb_pvt_err_lvt_site0 as comb_pvt_err_hvt_site3;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_NVT_SITE0;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_HVT_SITE0;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_LVT_SITE1;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_NVT_SITE1;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_HVT_SITE1;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_LVT_SITE2;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_NVT_SITE2;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_HVT_SITE2;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_LVT_SITE3;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_NVT_SITE3;
pub use COMB_PVT_ERR_LVT_SITE0 as COMB_PVT_ERR_HVT_SITE3;

pub use crate::apb_ctrl::{date as reg_date, DATE as REG_DATE};
