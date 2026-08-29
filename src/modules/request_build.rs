use super::definition::{CapturedRequest, TargetLanguage};

pub fn build_code(req: &CapturedRequest, target: &TargetLanguage) -> String {
    let body_str = String::from_utf8_lossy(&req.body);

    match target {
        TargetLanguage::Curl => build_curl(req, &body_str),
        TargetLanguage::Python => build_python(req, &body_str),
        TargetLanguage::Go => build_go(req, &body_str),
        TargetLanguage::Rust => build_rust(req, &body_str),
    }
}

fn build_curl(req: &CapturedRequest, body: &str) -> String {
    let mut code = format!("curl -X {} \"{}\"", req.method, req.url);
    for (k, v) in &req.headers {
        code.push_str(&format!(" \\\n  -H \"{}: {}\"", k, v));
    }
    if !body.is_empty() {
        code.push_str(&format!(" \\\n  --data '{}'", body.replace('\'', "'\\''")));
    }
    code
}

fn build_python(req: &CapturedRequest, body: &str) -> String {
    let mut headers_str = String::new();
    for (k, v) in &req.headers {
        headers_str.push_str(&format!("    '{}': '{}',\n", k, v));
    }

    format!(
        "import requests\n\nurl = \"{}\"\nheaders = {{\n{}}}\ndata = '''{}'''\n\nresponse = requests.request(\"{}\", url, headers=headers, data=data)\nprint(response.status_code)\nprint(response.text)\n",
        req.url, headers_str, body, req.method
    )
}

fn build_go(req: &CapturedRequest, body: &str) -> String {
    let mut headers_str = String::new();
    for (k, v) in &req.headers {
        headers_str.push_str(&format!("\treq.Header.Set(\"{}\", \"{}\")\n", k, v));
    }

    format!(
        "package main\n\nimport (\n\t\"fmt\"\n\t\"io\"\n\t\"net/http\"\n\t\"strings\"\n)\n\nfunc main() {{\n\turl := \"{}\"\n\tbody := strings.NewReader(`{}`)\n\treq, err := http.NewRequest(\"{}\", url, body)\n\tif err != nil {{ panic(err) }}\n{}\n\tresp, err := http.DefaultClient.Do(req)\n\tif err != nil {{ panic(err) }}\n\tdefer resp.Body.Close()\n\tb, _ := io.ReadAll(resp.Body)\n\tfmt.Println(string(b))\n}}\n",
        req.url, body, req.method, headers_str
    )
}

fn build_rust(req: &CapturedRequest, body: &str) -> String {
    let mut headers_str = String::new();
    for (k, v) in &req.headers {
        headers_str.push_str(&format!("    .header(\"{}\", \"{}\")\n", k, v));
    }

    format!(
        "#[tokio::main]\nasync fn main() -> Result<(), Box<dyn std::error::Error>> {{\n    let client = reqwest::Client::new();\n    let res = client.{}(\"{}\")\n{}\n    .body(r#\"{}\"#)\n    .send()\n    .await?;\n\n    println!(\"Status: {{}}\", res.status());\n    println!(\"Body: {{}}\", res.text().await?);\n    Ok(())\n}}\n",
        req.method.to_lowercase(),
        req.url,
        headers_str,
        body
    )
}
